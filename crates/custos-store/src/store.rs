use std::fs::{self, DirBuilder, File};
use std::io::{ErrorKind, Read};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, TransactionBehavior, params};
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;

use crate::legacy::{LegacyError, parse_legacy};
use crate::state::{ActivityEvent, ClassExclusion, Exclusion, Grant, PersistedState};

pub const STORE_SCHEMA_VERSION: i64 = 2;
pub const APPLICATION_ID: i64 = 0x4375_7374;
pub const DATABASE_NAME: &str = "custos.sqlite3";
pub const LEGACY_STATE_NAME: &str = "state.json";
const LEGACY_MAXIMUM_BYTES: u64 = 16 * 1024 * 1024;
const TEST_ISOLATION_VARIABLE: &str = "CUSTOS_TEST_ISOLATION";
const PRODUCTION_SETTINGS_MARKER: &str = "/Library/Application Support/Custos";

const SCHEMA: &str = "
CREATE TABLE grants (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    created_at_ms INTEGER NOT NULL
) STRICT;
CREATE TABLE exclusions (
    id INTEGER PRIMARY KEY,
    grant_id INTEGER NOT NULL REFERENCES grants(id) ON DELETE CASCADE,
    relative_path TEXT NOT NULL,
    UNIQUE (grant_id, relative_path)
) STRICT;
CREATE TABLE activity (
    id INTEGER PRIMARY KEY,
    at_ms INTEGER NOT NULL,
    kind TEXT NOT NULL,
    root_path TEXT NOT NULL,
    summary TEXT NOT NULL
) STRICT;
CREATE TABLE meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;
";

const CLASS_EXCLUSIONS_SCHEMA: &str = "
CREATE TABLE class_exclusions (
    id INTEGER PRIMARY KEY,
    grant_id INTEGER REFERENCES grants(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    UNIQUE (grant_id, kind)
) STRICT;
CREATE UNIQUE INDEX class_exclusions_all_folders ON class_exclusions (kind) WHERE grant_id IS NULL;
";

const UPGRADE_FAILED: &str =
    "Custos could not upgrade its settings database from schema 1. It was left unchanged.";

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("settings database error: {0}")]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug)]
pub enum OpenOutcome {
    Ready {
        store: Box<Store>,
        state: PersistedState,
        notice: Option<String>,
    },
    Unavailable {
        reason: String,
    },
}

#[derive(Debug)]
pub struct Store {
    connection: Connection,
    database_path: PathBuf,
}

enum LegacyImport {
    Absent,
    Imported {
        grants: usize,
        exclusions: usize,
        activity: usize,
        dropped: usize,
    },
    Skipped(String),
}

fn system_code(error: &std::io::Error) -> i32 {
    error.raw_os_error().unwrap_or(0)
}

const ISOLATION_REFUSAL: &str =
    "Test isolation is on, so Custos refused to open a settings folder under Library/Application Support.";

fn resolved_settings_path(directory: &Path, current: &Path) -> PathBuf {
    let absolute = if directory.is_absolute() {
        directory.to_path_buf()
    } else {
        current.join(directory)
    };
    let parts: Vec<Component<'_>> = absolute.components().collect();
    for split in (1..=parts.len()).rev() {
        let prefix: PathBuf = parts[..split].iter().collect();
        let Ok(mut resolved) = fs::canonicalize(&prefix) else {
            continue;
        };
        for part in &parts[split..] {
            match part {
                Component::Normal(name) => resolved.push(name),
                Component::ParentDir => {
                    resolved.pop();
                }
                Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
            }
        }
        return resolved;
    }
    absolute
}

fn is_production_settings_path(path: &Path) -> bool {
    path.to_string_lossy()
        .to_lowercase()
        .contains(&PRODUCTION_SETTINGS_MARKER.to_lowercase())
}

fn refuse_production_settings_when_isolated(directory: &Path) -> Result<(), String> {
    if std::env::var_os(TEST_ISOLATION_VARIABLE).is_none() {
        return Ok(());
    }
    let current = match std::env::current_dir() {
        Ok(current) => current,
        Err(_) if directory.is_absolute() => PathBuf::from("/"),
        Err(_) => return Err(ISOLATION_REFUSAL.to_owned()),
    };
    if is_production_settings_path(directory)
        || is_production_settings_path(&resolved_settings_path(directory, &current))
    {
        return Err(ISOLATION_REFUSAL.to_owned());
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Identity {
    device: u64,
    inode: u64,
}

impl Identity {
    fn of(stat: &rustix::fs::Stat) -> Self {
        Self {
            device: stat.st_dev as u64,
            inode: stat.st_ino,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpenStage {
    FolderChecked,
    DatabasePrepared,
    DatabaseIdentified,
}

struct SettingsFolder {
    path: PathBuf,
    descriptor: OwnedFd,
    identity: Identity,
}

const CHANGED_WHILE_OPENING: &str =
    "The settings database changed while Custos was opening it. It was left unchanged.";
const CHANGED_AFTER_SETUP: &str = "The settings database changed while Custos was setting it up, so Custos stopped using it. Settings will not be saved.";

#[cfg(target_os = "macos")]
fn no_symlinks() -> OFlags {
    OFlags::NOFOLLOW_ANY
}

#[cfg(not(target_os = "macos"))]
fn no_symlinks() -> OFlags {
    OFlags::NOFOLLOW
}

fn open_settings_folder(
    directory: &Path,
    observe: &mut dyn FnMut(OpenStage, &Path),
) -> Result<SettingsFolder, String> {
    let checked = match fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err("The settings folder is a symbolic link. Custos will not follow it.".to_owned());
        }
        Ok(metadata) if !metadata.is_dir() => {
            return Err("The settings location is not a folder. It was left unchanged.".to_owned());
        }
        Ok(metadata) => Some(Identity {
            device: metadata.dev(),
            inode: metadata.ino(),
        }),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(directory)
                .map_err(|error| {
                    format!(
                        "Custos could not create its settings folder (system code {}).",
                        system_code(&error)
                    )
                })?;
            None
        }
        Err(error) => {
            return Err(format!(
                "Custos could not check its settings folder (system code {}).",
                system_code(&error)
            ));
        }
    };
    let parts: Vec<Component<'_>> = directory.components().collect();
    let Some((Component::Normal(leaf), parent_parts)) = parts.split_last() else {
        return Err("The settings folder must be named by an ordinary path.".to_owned());
    };
    let parent: PathBuf = if parent_parts.is_empty() {
        PathBuf::from(".")
    } else {
        parent_parts.iter().collect()
    };
    let parent_path = fs::canonicalize(&parent).map_err(|error| {
        format!(
            "Custos could not resolve its settings folder (system code {}).",
            system_code(&error)
        )
    })?;
    let path = parent_path.join(leaf);
    observe(OpenStage::FolderChecked, &path);
    let parent_descriptor = rustix::fs::open(
        &parent_path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | no_symlinks(),
        Mode::empty(),
    )
    .map_err(|errno| {
        format!(
            "Custos could not open the folder that holds its settings (system code {}).",
            errno.raw_os_error()
        )
    })?;
    let descriptor = rustix::fs::openat(
        &parent_descriptor,
        *leaf,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(|errno| {
        let is_symlink = rustix::fs::statat(&parent_descriptor, *leaf, AtFlags::SYMLINK_NOFOLLOW)
            .is_ok_and(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::Symlink);
        if errno == Errno::LOOP || is_symlink {
            "The settings folder is a symbolic link. Custos will not follow it.".to_owned()
        } else {
            format!(
                "Custos could not open its settings folder (system code {}).",
                errno.raw_os_error()
            )
        }
    })?;
    let stat = rustix::fs::fstat(&descriptor).map_err(|errno| {
        format!(
            "Custos could not check its settings folder (system code {}).",
            errno.raw_os_error()
        )
    })?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::Directory
        || checked.is_some_and(|expected| expected != Identity::of(&stat))
    {
        return Err("The settings folder changed while Custos was opening it.".to_owned());
    }
    rustix::fs::fchmod(&descriptor, Mode::from_raw_mode(0o700)).map_err(|errno| {
        format!(
            "Custos could not restrict its settings folder (system code {}).",
            errno.raw_os_error()
        )
    })?;
    Ok(SettingsFolder {
        path,
        identity: Identity::of(&stat),
        descriptor,
    })
}

fn prepare_database_file(folder: &SettingsFolder) -> Result<(), String> {
    match rustix::fs::statat(&folder.descriptor, DATABASE_NAME, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => match FileType::from_raw_mode(stat.st_mode) {
            FileType::Symlink => {
                Err("The settings database is a symbolic link. Custos will not follow it.".to_owned())
            }
            FileType::RegularFile => Ok(()),
            _ => Err("The settings database is not a regular file. It was left unchanged.".to_owned()),
        },
        Err(Errno::NOENT) => {
            let created = rustix::fs::openat(
                &folder.descriptor,
                DATABASE_NAME,
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::from_raw_mode(0o600),
            )
            .map_err(|errno| {
                format!(
                    "Custos could not create its settings database (system code {}).",
                    errno.raw_os_error()
                )
            })?;
            drop(created);
            Ok(())
        }
        Err(errno) => Err(format!(
            "Custos could not check its settings database (system code {}).",
            errno.raw_os_error()
        )),
    }
}

fn read_legacy(folder: &SettingsFolder) -> Result<Option<Vec<u8>>, String> {
    let descriptor = match rustix::fs::openat(
        &folder.descriptor,
        LEGACY_STATE_NAME,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    ) {
        Ok(descriptor) => descriptor,
        Err(Errno::NOENT) => return Ok(None),
        Err(Errno::LOOP) => return Err("it is a symbolic link".to_owned()),
        Err(errno) => {
            return Err(format!(
                "it could not be opened (system code {})",
                errno.raw_os_error()
            ));
        }
    };
    let stat = rustix::fs::fstat(&descriptor)
        .map_err(|errno| format!("it could not be checked (system code {})", errno.raw_os_error()))?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err("it is not a regular file".to_owned());
    }
    if u64::try_from(stat.st_size).unwrap_or(u64::MAX) > LEGACY_MAXIMUM_BYTES {
        return Err("it is larger than 16 MiB".to_owned());
    }
    let mut bytes = Vec::new();
    File::from(descriptor)
        .take(LEGACY_MAXIMUM_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("it could not be read (system code {})", system_code(&error)))?;
    if bytes.len() as u64 > LEGACY_MAXIMUM_BYTES {
        return Err("it is larger than 16 MiB".to_owned());
    }
    Ok(Some(bytes))
}

const SQLITE_HEADER_MAGIC: &[u8; 16] = b"SQLite format 3\0";
const HEADER_LENGTH: usize = 100;
const USER_VERSION_OFFSET: usize = 60;
const APPLICATION_ID_OFFSET: usize = 68;

fn header_word(header: &[u8], offset: usize) -> Option<i64> {
    let bytes: [u8; 4] = header.get(offset..offset + 4)?.try_into().ok()?;
    Some(i64::from(i32::from_be_bytes(bytes)))
}

fn current_identity(folder: &SettingsFolder) -> Option<Identity> {
    rustix::fs::statat(&folder.descriptor, DATABASE_NAME, AtFlags::SYMLINK_NOFOLLOW)
        .ok()
        .filter(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile)
        .map(|stat| Identity::of(&stat))
}

fn folder_still_in_place(folder: &SettingsFolder) -> bool {
    fs::symlink_metadata(&folder.path)
        .map(|metadata| {
            !metadata.file_type().is_symlink()
                && Identity {
                    device: metadata.dev(),
                    inode: metadata.ino(),
                } == folder.identity
        })
        .unwrap_or(false)
}

fn verify_unchanged(folder: &SettingsFolder, expected: Identity) -> Result<(), String> {
    if current_identity(folder) == Some(expected) && folder_still_in_place(folder) {
        Ok(())
    } else {
        Err(CHANGED_WHILE_OPENING.to_owned())
    }
}

fn identify_before_writing(folder: &SettingsFolder) -> Result<(OwnedFd, Identity), String> {
    let unreadable = || "The settings database could not be read. It was left unchanged.".to_owned();
    let descriptor = rustix::fs::openat(
        &folder.descriptor,
        DATABASE_NAME,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(|errno| {
        if errno == Errno::LOOP {
            "The settings database is a symbolic link. Custos will not follow it.".to_owned()
        } else {
            unreadable()
        }
    })?;
    let stat = rustix::fs::fstat(&descriptor).map_err(|_| unreadable())?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err("The settings database is not a regular file. It was left unchanged.".to_owned());
    }
    let identity = Identity::of(&stat);
    let mut header = vec![0u8; HEADER_LENGTH];
    let mut filled = 0;
    while filled < HEADER_LENGTH {
        let read =
            rustix::io::pread(&descriptor, &mut header[filled..], filled as u64).map_err(|_| unreadable())?;
        if read == 0 {
            break;
        }
        filled += read;
    }
    header.truncate(filled);
    if header.is_empty() {
        return Ok((descriptor, identity));
    }
    if header.len() < HEADER_LENGTH || !header.starts_with(SQLITE_HEADER_MAGIC) {
        return Err(unreadable());
    }
    let application_id = header_word(&header, APPLICATION_ID_OFFSET).ok_or_else(unreadable)?;
    let user_version = header_word(&header, USER_VERSION_OFFSET).ok_or_else(unreadable)?;
    if application_id == APPLICATION_ID {
        if user_version > STORE_SCHEMA_VERSION {
            return Err(format!(
                "Settings were written with schema {user_version}, which this version does not understand. They were left unchanged."
            ));
        }
        return Ok((descriptor, identity));
    }
    if application_id != 0 {
        return Err("The settings database was not written by Custos. It was left unchanged.".to_owned());
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_NOFOLLOW
        | OpenFlags::SQLITE_OPEN_NO_MUTEX
        | OpenFlags::SQLITE_OPEN_EXRESCODE;
    let probe =
        Connection::open_with_flags(folder.path.join(DATABASE_NAME), flags).map_err(|_| unreadable())?;
    verify_unchanged(folder, identity)?;
    let tables: i64 = probe
        .query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get(0))
        .map_err(|_| unreadable())?;
    let probed_version: i64 = probe
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| unreadable())?;
    drop(probe);
    if tables == 0 && probed_version == 0 {
        Ok((descriptor, identity))
    } else {
        Err("The settings database was not written by Custos. It was left unchanged.".to_owned())
    }
}

fn configure(connection: &Connection) -> rusqlite::Result<()> {
    connection.busy_timeout(Duration::from_secs(2))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    connection.pragma_update(None, "secure_delete", true)?;
    connection.pragma_update(None, "synchronous", "FULL")?;
    connection.pragma_update(None, "fullfsync", true)?;
    Ok(())
}

fn upgrade_from_schema_1(connection: &mut Connection) -> rusqlite::Result<()> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    transaction.execute_batch(CLASS_EXCLUSIONS_SCHEMA)?;
    transaction.pragma_update(None, "user_version", STORE_SCHEMA_VERSION)?;
    set_meta(&transaction, "upgraded_from_schema", "1")?;
    transaction.commit()
}

fn write_state(connection: &Connection, state: &PersistedState) -> rusqlite::Result<()> {
    connection.execute("DELETE FROM class_exclusions", [])?;
    connection.execute("DELETE FROM exclusions", [])?;
    connection.execute("DELETE FROM activity", [])?;
    connection.execute("DELETE FROM grants", [])?;
    {
        let mut insert =
            connection.prepare("INSERT INTO grants (id, path, created_at_ms) VALUES (?1, ?2, ?3)")?;
        for grant in &state.grants {
            insert.execute(params![grant.id, grant.path, grant.created_at_ms])?;
        }
    }
    {
        let mut insert =
            connection.prepare("INSERT INTO exclusions (id, grant_id, relative_path) VALUES (?1, ?2, ?3)")?;
        for exclusion in &state.exclusions {
            insert.execute(params![exclusion.id, exclusion.grant_id, exclusion.relative_path])?;
        }
    }
    {
        let mut insert =
            connection.prepare("INSERT INTO class_exclusions (id, grant_id, kind) VALUES (?1, ?2, ?3)")?;
        for exclusion in &state.class_exclusions {
            insert.execute(params![exclusion.id, exclusion.grant_id, exclusion.kind])?;
        }
    }
    {
        let mut insert = connection.prepare(
            "INSERT INTO activity (id, at_ms, kind, root_path, summary) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for event in &state.activity {
            insert.execute(params![
                event.id,
                event.at_ms,
                event.kind,
                event.root_path,
                event.summary
            ])?;
        }
    }
    set_meta(connection, "next_id", &state.next_id.to_string())
}

fn set_meta(connection: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

fn load_state(connection: &Connection) -> rusqlite::Result<PersistedState> {
    let grants = connection
        .prepare("SELECT id, path, created_at_ms FROM grants ORDER BY id")?
        .query_map([], |row| {
            Ok(Grant {
                id: row.get(0)?,
                path: row.get(1)?,
                created_at_ms: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let exclusions = connection
        .prepare("SELECT id, grant_id, relative_path FROM exclusions ORDER BY id")?
        .query_map([], |row| {
            Ok(Exclusion {
                id: row.get(0)?,
                grant_id: row.get(1)?,
                relative_path: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let class_exclusions = connection
        .prepare("SELECT id, grant_id, kind FROM class_exclusions ORDER BY id")?
        .query_map([], |row| {
            Ok(ClassExclusion {
                id: row.get(0)?,
                grant_id: row.get(1)?,
                kind: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let activity = connection
        .prepare("SELECT id, at_ms, kind, root_path, summary FROM activity ORDER BY id")?
        .query_map([], |row| {
            Ok(ActivityEvent {
                id: row.get(0)?,
                at_ms: row.get(1)?,
                kind: row.get(2)?,
                root_path: row.get(3)?,
                summary: row.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let stored_next: Option<String> = connection
        .query_row("SELECT value FROM meta WHERE key = 'next_id'", [], |row| {
            row.get(0)
        })
        .ok();
    let highest = grants
        .iter()
        .map(|grant| grant.id)
        .chain(exclusions.iter().map(|exclusion| exclusion.id))
        .chain(class_exclusions.iter().map(|exclusion| exclusion.id))
        .chain(activity.iter().map(|event| event.id))
        .max()
        .unwrap_or(0);
    let next_id = stored_next
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(1)
        .max(highest.saturating_add(1));
    Ok(PersistedState {
        grants,
        exclusions,
        class_exclusions,
        activity,
        next_id,
    })
}

fn import_notice(import: &LegacyImport) -> Option<(String, &'static str)> {
    match import {
        LegacyImport::Absent => None,
        LegacyImport::Imported {
            grants,
            exclusions,
            activity,
            dropped,
        } => {
            let mut text = format!(
                "Custos imported {grants} granted folders, {exclusions} exclusions, and {activity} activity notes from the version 0.1 settings file (state.json). That file was left unchanged."
            );
            if *dropped > 0 {
                text.push_str(&format!(" {dropped} entries that referred to missing folders or exceeded the history limit were not imported."));
            }
            Some((text, "settingsImported"))
        }
        LegacyImport::Skipped(reason) => Some((
            format!(
                "The version 0.1 settings file (state.json) was not imported because {reason}. It was left unchanged."
            ),
            "settingsImportSkipped",
        )),
    }
}

impl Store {
    pub fn open(directory: &Path, now_ms: i64) -> OpenOutcome {
        Self::open_observed(directory, now_ms, &mut |_, _| {})
    }

    fn open_observed(
        directory: &Path,
        now_ms: i64,
        observe: &mut dyn FnMut(OpenStage, &Path),
    ) -> OpenOutcome {
        match Self::open_checked(directory, now_ms, observe) {
            Ok((store, state, notice)) => OpenOutcome::Ready {
                store: Box::new(store),
                state,
                notice,
            },
            Err(reason) => OpenOutcome::Unavailable { reason },
        }
    }

    pub fn database_path(&self) -> &Path {
        &self.database_path
    }

    fn open_checked(
        directory: &Path,
        now_ms: i64,
        observe: &mut dyn FnMut(OpenStage, &Path),
    ) -> Result<(Store, PersistedState, Option<String>), String> {
        refuse_production_settings_when_isolated(directory)?;
        let folder = open_settings_folder(directory, observe)?;
        refuse_production_settings_when_isolated(&folder.path)?;
        let database_path = folder.path.join(DATABASE_NAME);
        prepare_database_file(&folder)?;
        observe(OpenStage::DatabasePrepared, &folder.path);
        let unreadable = || "The settings database could not be read. It was left unchanged.".to_owned();
        let (database_descriptor, identity) = identify_before_writing(&folder)?;
        observe(OpenStage::DatabaseIdentified, &folder.path);
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NOFOLLOW
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_EXRESCODE;
        let mut connection = Connection::open_with_flags(&database_path, flags)
            .map_err(|_| "The settings database could not be opened. It was left unchanged.".to_owned())?;
        verify_unchanged(&folder, identity)?;
        configure(&connection).map_err(|_| unreadable())?;
        let application_id: i64 = connection
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .map_err(|_| unreadable())?;
        let user_version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|_| unreadable())?;
        let tables: i64 = connection
            .query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get(0))
            .map_err(|_| unreadable())?;
        let mut notice = None;
        let mut created = false;
        if application_id == 0 && user_version == 0 && tables == 0 {
            let import = match read_legacy(&folder) {
                Ok(None) => (LegacyImport::Absent, PersistedState::default()),
                Ok(Some(bytes)) => match parse_legacy(&bytes) {
                    Ok(legacy) => (
                        LegacyImport::Imported {
                            grants: legacy.state.grants.len(),
                            exclusions: legacy.state.exclusions.len(),
                            activity: legacy.state.activity.len(),
                            dropped: legacy.dropped_exclusions + legacy.dropped_activity,
                        },
                        legacy.state,
                    ),
                    Err(
                        error @ (LegacyError::UnsupportedSchema(_)
                        | LegacyError::Malformed
                        | LegacyError::BadDate),
                    ) => (
                        LegacyImport::Skipped(error.to_string()),
                        PersistedState::default(),
                    ),
                },
                Err(reason) => (LegacyImport::Skipped(reason), PersistedState::default()),
            };
            let (import, mut initial) = import;
            let message = import_notice(&import);
            if let Some((text, kind)) = &message {
                initial.record_activity(now_ms, kind, "", text);
            }
            let transaction = connection
                .transaction_with_behavior(TransactionBehavior::Exclusive)
                .map_err(|_| unreadable())?;
            let initialised = transaction
                .execute_batch(SCHEMA)
                .and_then(|()| transaction.execute_batch(CLASS_EXCLUSIONS_SCHEMA))
                .and_then(|()| transaction.pragma_update(None, "application_id", APPLICATION_ID))
                .and_then(|()| transaction.pragma_update(None, "user_version", STORE_SCHEMA_VERSION))
                .and_then(|()| write_state(&transaction, &initial))
                .and_then(|()| {
                    let record = match &import {
                        LegacyImport::Absent => "absent".to_owned(),
                        LegacyImport::Imported { grants, exclusions, activity, dropped } => format!(
                            "imported grants={grants} exclusions={exclusions} activity={activity} dropped={dropped}"
                        ),
                        LegacyImport::Skipped(reason) => format!("skipped: {reason}"),
                    };
                    set_meta(&transaction, "legacy_import", &record)
                })
                .and_then(|()| transaction.commit());
            initialised.map_err(|_| {
                "Custos could not initialise its settings database. It was left unchanged.".to_owned()
            })?;
            notice = message.map(|(text, _)| text);
            created = true;
        } else if application_id != APPLICATION_ID {
            return Err("The settings database was not written by Custos. It was left unchanged.".to_owned());
        } else if user_version > STORE_SCHEMA_VERSION {
            return Err(format!(
                "Settings were written with schema {user_version}, which this version does not understand. They were left unchanged."
            ));
        } else if user_version < 1 {
            return Err("The settings database is incomplete. It was left unchanged.".to_owned());
        } else if user_version == 1 {
            upgrade_from_schema_1(&mut connection).map_err(|_| UPGRADE_FAILED.to_owned())?;
        }
        let state = load_state(&connection).map_err(|_| unreadable())?;
        verify_unchanged(&folder, identity).map_err(|reason| {
            if created {
                CHANGED_AFTER_SETUP.to_owned()
            } else {
                reason
            }
        })?;
        rustix::fs::fchmod(&database_descriptor, Mode::from_raw_mode(0o600)).map_err(|errno| {
            format!(
                "Custos could not restrict its settings database (system code {}).",
                errno.raw_os_error()
            )
        })?;
        Ok((
            Store {
                connection,
                database_path,
            },
            state,
            notice,
        ))
    }

    pub fn save(&mut self, state: &PersistedState) -> Result<(), StoreError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        write_state(&transaction, state)?;
        transaction.commit()?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn connection(&self) -> &Connection {
        &self.connection
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use super::*;

    fn ready(directory: &Path) -> (Store, PersistedState, Option<String>) {
        match Store::open(directory, 1_700_000_000_000) {
            OpenOutcome::Ready { store, state, notice } => (*store, state, notice),
            OpenOutcome::Unavailable { reason } => panic!("unexpected refusal: {reason}"),
        }
    }

    fn refused(directory: &Path) -> String {
        match Store::open(directory, 0) {
            OpenOutcome::Ready { .. } => panic!("expected a refusal"),
            OpenOutcome::Unavailable { reason } => reason,
        }
    }

    fn mode(path: &Path) -> u32 {
        fs::symlink_metadata(path).expect("metadata").permissions().mode() & 0o777
    }

    #[test]
    fn settings_permissions_schema_and_symlink_refusal() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        let (mut store, mut state, notice) = ready(&directory);
        assert!(notice.is_none());
        assert!(state.grants.is_empty());
        let id = state.allocate_id();
        state.grants.push(Grant {
            id,
            path: "/tmp/example".to_owned(),
            created_at_ms: 1_700_000_000_000,
        });
        store.save(&state).expect("save");
        drop(store);
        let (_, reloaded, _) = ready(&directory);
        assert_eq!(reloaded.grants, state.grants);
        assert!(reloaded.next_id() > id);
        assert_eq!(mode(&directory.join(DATABASE_NAME)), 0o600);
        assert_eq!(mode(&directory), 0o700);

        let newer = STORE_SCHEMA_VERSION + 1;
        let connection = Connection::open(directory.join(DATABASE_NAME)).expect("raw open");
        connection
            .pragma_update(None, "user_version", newer)
            .expect("bump schema");
        drop(connection);
        let before = fs::read(directory.join(DATABASE_NAME)).expect("read");
        let reason = refused(&directory);
        assert!(reason.contains(&format!("schema {newer}")), "{reason}");
        assert_eq!(fs::read(directory.join(DATABASE_NAME)).expect("read"), before);

        let other = temp.path().join("Other");
        fs::create_dir(&other).expect("mkdir");
        let elsewhere = other.join("elsewhere.sqlite3");
        fs::write(&elsewhere, b"keep").expect("write");
        symlink(&elsewhere, other.join(DATABASE_NAME)).expect("symlink");
        let reason = refused(&other);
        assert!(reason.contains("symbolic link"), "{reason}");
        assert_eq!(fs::read(&elsewhere).expect("read"), b"keep");

        let linked = temp.path().join("LinkedFolder");
        symlink(&other, &linked).expect("folder symlink");
        assert!(refused(&linked).contains("settings folder is a symbolic link"));
    }

    #[test]
    fn unreadable_or_foreign_databases_are_left_unchanged() {
        let temp = tempfile::tempdir().expect("temp");
        fs::write(
            temp.path().join(DATABASE_NAME),
            b"not a database at all, just bytes that must survive",
        )
        .expect("write");
        let before = fs::read(temp.path().join(DATABASE_NAME)).expect("read");
        let reason = refused(temp.path());
        assert!(reason.contains("could not be read"), "{reason}");
        assert_eq!(fs::read(temp.path().join(DATABASE_NAME)).expect("read"), before);

        let foreign = temp.path().join("foreign");
        fs::create_dir(&foreign).expect("mkdir");
        let connection = Connection::open(foreign.join(DATABASE_NAME)).expect("open");
        connection
            .execute_batch("CREATE TABLE other (x INTEGER); INSERT INTO other VALUES (1);")
            .expect("create");
        drop(connection);
        let reason = refused(&foreign);
        assert!(reason.contains("not written by Custos"), "{reason}");
    }

    #[test]
    fn foreign_database_with_a_hot_journal_is_not_touched() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        fs::create_dir(&source).expect("mkdir");
        let original = source.join(DATABASE_NAME);
        let connection = Connection::open(&original).expect("open");
        connection
            .execute_batch("PRAGMA cache_size = 1; CREATE TABLE notes (body TEXT); BEGIN IMMEDIATE;")
            .expect("begin");
        for index in 0..3_000 {
            connection
                .execute("INSERT INTO notes (body) VALUES (?1)", [format!("{index:0>200}")])
                .expect("insert");
        }
        let journal = source.join(format!("{DATABASE_NAME}-journal"));
        assert!(journal.exists(), "journal was not written");
        let target = temp.path().join("target");
        fs::create_dir(&target).expect("mkdir");
        fs::copy(&original, target.join(DATABASE_NAME)).expect("copy database");
        fs::copy(&journal, target.join(format!("{DATABASE_NAME}-journal"))).expect("copy journal");
        connection.execute_batch("ROLLBACK;").expect("rollback");
        drop(connection);
        let database_before = fs::read(target.join(DATABASE_NAME)).expect("read");
        let journal_before = fs::read(target.join(format!("{DATABASE_NAME}-journal"))).expect("read");
        let reason = refused(&target);
        assert!(
            reason.contains("not written by Custos") || reason.contains("could not be read"),
            "{reason}"
        );
        assert_eq!(
            fs::read(target.join(DATABASE_NAME)).expect("read"),
            database_before
        );
        assert_eq!(
            fs::read(target.join(format!("{DATABASE_NAME}-journal"))).expect("read"),
            journal_before
        );
    }

    #[test]
    fn custos_database_with_a_hot_journal_is_recovered_on_open() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        let (mut store, mut state, _) = ready(&source);
        let id = state.allocate_id();
        state.grants.push(Grant {
            id,
            path: "/kept".to_owned(),
            created_at_ms: 1,
        });
        store.save(&state).expect("save");
        drop(store);
        let original = source.join(DATABASE_NAME);
        let journal = source.join(format!("{DATABASE_NAME}-journal"));
        let connection = Connection::open(&original).expect("open");
        connection
            .execute_batch("PRAGMA cache_size = 1; BEGIN IMMEDIATE;")
            .expect("begin");
        for index in 0..3_000 {
            connection
                .execute(
                    "INSERT INTO meta (key, value) VALUES (?1, ?2)",
                    [format!("spill-{index}"), format!("{index:0>200}")],
                )
                .expect("insert");
        }
        assert!(journal.exists(), "journal was not written");
        let target = temp.path().join("target");
        fs::create_dir(&target).expect("mkdir");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o700)).expect("chmod");
        fs::copy(&original, target.join(DATABASE_NAME)).expect("copy database");
        fs::copy(&journal, target.join(format!("{DATABASE_NAME}-journal"))).expect("copy journal");
        connection.execute_batch("ROLLBACK;").expect("rollback");
        drop(connection);
        let (store, recovered, _) = ready(&target);
        assert_eq!(recovered.grants.len(), 1);
        assert_eq!(recovered.grants[0].path, "/kept");
        let spilled: i64 = store
            .connection()
            .query_row("SELECT count(*) FROM meta WHERE key LIKE 'spill-%'", [], |row| {
                row.get(0)
            })
            .expect("count");
        assert_eq!(spilled, 0);
        assert!(!target.join(format!("{DATABASE_NAME}-journal")).exists());
    }

    #[test]
    fn newer_or_foreign_headers_are_refused_before_any_write() {
        let temp = tempfile::tempdir().expect("temp");
        let (store, _, _) = ready(temp.path());
        drop(store);
        let path = temp.path().join(DATABASE_NAME);
        let mut bytes = fs::read(&path).expect("read");
        bytes[APPLICATION_ID_OFFSET..APPLICATION_ID_OFFSET + 4]
            .copy_from_slice(&0x1234_5678u32.to_be_bytes());
        fs::write(&path, &bytes).expect("write");
        assert!(refused(temp.path()).contains("not written by Custos"));
        assert_eq!(fs::read(&path).expect("read"), bytes);
        let short = tempfile::tempdir().expect("temp");
        fs::write(short.path().join(DATABASE_NAME), b"SQLite format 3\0").expect("write");
        assert!(refused(short.path()).contains("could not be read"));
    }

    #[test]
    fn import_recovers_after_a_failed_attempt_and_after_database_loss() {
        let temp = tempfile::tempdir().expect("temp");
        let legacy = r#"{"activity":[],"exclusions":[],"grants":[{"createdAt":"2026-12-01T00:52:00Z","id":"G","path":"/work"}],"schemaVersion":1}"#;
        fs::write(temp.path().join(LEGACY_STATE_NAME), legacy).expect("write");
        let database = temp.path().join(DATABASE_NAME);
        fs::write(&database, b"").expect("empty database");
        fs::set_permissions(&database, fs::Permissions::from_mode(0o400)).expect("read-only");
        let reason = refused(temp.path());
        assert!(
            reason.contains("could not be opened") || reason.contains("initialise"),
            "{reason}"
        );
        assert_eq!(
            fs::read_to_string(temp.path().join(LEGACY_STATE_NAME)).expect("read"),
            legacy
        );
        fs::set_permissions(&database, fs::Permissions::from_mode(0o600)).expect("writable");
        let (_, first, notice) = ready(temp.path());
        assert!(notice.is_some());
        assert_eq!(first.grants[0].path, "/work");
        fs::remove_file(&database).expect("simulate database loss");
        let (_, again, notice) = ready(temp.path());
        assert!(notice.is_some());
        assert_eq!(again.grants.len(), 1);
        assert_eq!(again.grants[0].path, "/work");
        assert_eq!(
            fs::read_to_string(temp.path().join(LEGACY_STATE_NAME)).expect("read"),
            legacy
        );
    }

    #[test]
    fn isolated_runs_refuse_production_settings_folders() {
        assert!(
            std::env::var_os(TEST_ISOLATION_VARIABLE).is_some(),
            "tests must run through cargo so that .cargo/config.toml enables test isolation"
        );
        let temp = tempfile::tempdir().expect("temp");
        let production_shaped = temp.path().join("Library/Application Support/Custos");
        let reason = refused(&production_shaped);
        assert!(reason.contains("Test isolation is on"), "{reason}");
        assert!(!production_shaped.exists());
    }

    #[test]
    fn isolation_guard_resolves_case_dot_dot_and_symlinked_paths() {
        let temp = tempfile::tempdir().expect("temp");
        let library = temp.path().join("Library");
        let support = library.join("Application Support");
        let lower_case = library.join("application support/Custos");
        let reason = refused(&lower_case);
        assert!(reason.contains("Test isolation is on"), "{reason}");
        assert!(!library.exists());
        let dotted = support.join("missing/../Custos");
        let reason = refused(&dotted);
        assert!(reason.contains("Test isolation is on"), "{reason}");
        assert!(!library.exists());
        fs::create_dir_all(&support).expect("support");
        let alias = temp.path().join("alias");
        symlink(&support, &alias).expect("symlink");
        let reason = refused(&alias.join("Custos"));
        assert!(reason.contains("Test isolation is on"), "{reason}");
        assert!(!support.join("Custos").exists());
        let current = temp.path();
        assert!(is_production_settings_path(&resolved_settings_path(
            Path::new("Library/Application Support/Custos"),
            current
        )));
        assert!(!is_production_settings_path(&resolved_settings_path(
            Path::new("Library/Application Support/Other"),
            current
        )));
    }

    #[test]
    fn settings_folder_swapped_before_it_is_opened_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        drop(ready(&directory));
        let elsewhere = temp.path().join("elsewhere");
        fs::create_dir(&elsewhere).expect("elsewhere");
        let reason = refused_with(&directory, OpenStage::FolderChecked, &mut |folder| {
            fs::rename(folder, temp.path().join("Custos-moved")).expect("move");
            symlink(&elsewhere, folder).expect("symlink");
        });
        assert!(reason.contains("symbolic link"), "{reason}");
        assert!(!elsewhere.join(DATABASE_NAME).exists());
        fs::remove_file(&directory).expect("remove link");
        fs::rename(temp.path().join("Custos-moved"), &directory).expect("restore");
        let reason = refused_with(&directory, OpenStage::FolderChecked, &mut |folder| {
            fs::rename(folder, temp.path().join("Custos-moved")).expect("move");
            fs::create_dir(folder).expect("replacement");
        });
        assert!(reason.contains("changed while Custos was opening it"), "{reason}");
        assert!(!directory.join(DATABASE_NAME).exists());
    }

    fn refused_with(directory: &Path, stage: OpenStage, act: &mut dyn FnMut(&Path)) -> String {
        let mut observe = |current: OpenStage, folder: &Path| {
            if current == stage {
                act(folder);
            }
        };
        match Store::open_observed(directory, 0, &mut observe) {
            OpenOutcome::Ready { .. } => panic!("expected a refusal"),
            OpenOutcome::Unavailable { reason } => reason,
        }
    }

    fn second_custos_database(temp: &Path) -> PathBuf {
        let other = temp.join("other-store");
        let (mut store, mut state, _) = ready(&other);
        let id = state.allocate_id();
        state.grants.push(Grant {
            id,
            path: "/planted".to_owned(),
            created_at_ms: 2,
        });
        store.save(&state).expect("save");
        drop(store);
        other.join(DATABASE_NAME)
    }

    #[test]
    fn symlink_planted_before_the_header_read_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        drop(ready(&directory));
        let planted = second_custos_database(temp.path());
        let planted_before = fs::read(&planted).expect("read");
        let validated_before = fs::read(directory.join(DATABASE_NAME)).expect("read");
        let reason = refused_with(&directory, OpenStage::DatabasePrepared, &mut |folder| {
            fs::rename(folder.join(DATABASE_NAME), folder.join("moved.sqlite3")).expect("rename");
            symlink(&planted, folder.join(DATABASE_NAME)).expect("symlink");
        });
        assert!(reason.contains("symbolic link"), "{reason}");
        assert_eq!(fs::read(&planted).expect("read"), planted_before);
        assert_eq!(
            fs::read(directory.join("moved.sqlite3")).expect("read"),
            validated_before
        );
    }

    #[test]
    fn database_replaced_after_validation_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        drop(ready(&directory));
        let planted = second_custos_database(temp.path());
        let planted_bytes = fs::read(&planted).expect("read");
        let validated_before = fs::read(directory.join(DATABASE_NAME)).expect("read");
        let reason = refused_with(&directory, OpenStage::DatabaseIdentified, &mut |folder| {
            fs::rename(folder.join(DATABASE_NAME), folder.join("validated.sqlite3")).expect("rename");
            fs::write(folder.join(DATABASE_NAME), &planted_bytes).expect("plant");
        });
        assert_eq!(reason, CHANGED_WHILE_OPENING);
        assert_eq!(
            fs::read(directory.join("validated.sqlite3")).expect("read"),
            validated_before
        );
        assert_eq!(
            fs::read(directory.join(DATABASE_NAME)).expect("read"),
            planted_bytes
        );
    }

    #[test]
    fn settings_folder_replaced_after_validation_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        drop(ready(&directory));
        let planted = second_custos_database(temp.path());
        let planted_bytes = fs::read(&planted).expect("read");
        let validated_before = fs::read(directory.join(DATABASE_NAME)).expect("read");
        let moved = temp.path().join("Custos-moved");
        let reason = refused_with(&directory, OpenStage::DatabaseIdentified, &mut |folder| {
            fs::rename(folder, &moved).expect("move folder");
            fs::create_dir(folder).expect("new folder");
            fs::write(folder.join(DATABASE_NAME), &planted_bytes).expect("plant");
        });
        assert_eq!(reason, CHANGED_WHILE_OPENING);
        assert_eq!(
            fs::read(moved.join(DATABASE_NAME)).expect("read"),
            validated_before
        );
        assert_eq!(
            fs::read(directory.join(DATABASE_NAME)).expect("read"),
            planted_bytes
        );
    }

    #[test]
    fn legacy_file_replaced_by_a_symlink_is_not_followed() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        fs::create_dir(&directory).expect("mkdir");
        let outside = temp.path().join("outside.json");
        let legacy = r#"{"activity":[],"exclusions":[],"grants":[{"createdAt":"2026-12-01T00:52:00Z","id":"G","path":"/outside"}],"schemaVersion":1}"#;
        fs::write(&outside, legacy).expect("write");
        let mut observe = |stage: OpenStage, folder: &Path| {
            if stage == OpenStage::DatabasePrepared {
                symlink(&outside, folder.join(LEGACY_STATE_NAME)).expect("symlink");
            }
        };
        let OpenOutcome::Ready { state, notice, .. } = Store::open_observed(&directory, 0, &mut observe)
        else {
            panic!("expected the store to open");
        };
        assert!(state.grants.is_empty());
        assert!(notice.expect("notice").contains("symbolic link"));
        assert_eq!(fs::read_to_string(&outside).expect("read"), legacy);
    }

    #[test]
    fn legacy_settings_are_imported_once_and_left_unchanged() {
        let temp = tempfile::tempdir().expect("temp");
        let legacy = r#"{"activity":[{"at":"2026-12-01T00:52:00Z","id":"A","kind":"grantAdded","rootPath":"/work","summary":"Granted a folder for metadata scanning."}],"exclusions":[{"grantID":"G","id":"E","relativePath":"node_modules"}],"grants":[{"createdAt":"2026-12-01T00:52:00Z","id":"G","path":"/work"}],"schemaVersion":1}"#;
        fs::write(temp.path().join(LEGACY_STATE_NAME), legacy).expect("write");
        let (_, state, notice) = ready(temp.path());
        let notice = notice.expect("notice");
        assert!(
            notice.contains("imported 1 granted folders, 1 exclusions, and 1 activity notes"),
            "{notice}"
        );
        assert_eq!(state.grants[0].path, "/work");
        assert_eq!(state.exclusions[0].relative_path, "node_modules");
        assert_eq!(state.activity.len(), 2);
        assert_eq!(state.activity[1].kind, "settingsImported");
        assert_eq!(
            fs::read_to_string(temp.path().join(LEGACY_STATE_NAME)).expect("read"),
            legacy
        );
        let (_, again, second_notice) = ready(temp.path());
        assert!(second_notice.is_none());
        assert_eq!(again, state);
    }

    #[test]
    fn unsupported_legacy_settings_are_skipped_and_left_unchanged() {
        let temp = tempfile::tempdir().expect("temp");
        let legacy = r#"{"schemaVersion":2,"other":true}"#;
        fs::write(temp.path().join(LEGACY_STATE_NAME), legacy).expect("write");
        let (_, state, notice) = ready(temp.path());
        assert!(notice.expect("notice").contains("schema 2"));
        assert!(state.grants.is_empty());
        assert_eq!(state.activity[0].kind, "settingsImportSkipped");
        assert_eq!(
            fs::read_to_string(temp.path().join(LEGACY_STATE_NAME)).expect("read"),
            legacy
        );

        let linked = tempfile::tempdir().expect("temp");
        let real = linked.path().join("real.json");
        fs::write(&real, legacy).expect("write");
        symlink(&real, linked.path().join(LEGACY_STATE_NAME)).expect("symlink");
        let (_, _, notice) = ready(linked.path());
        assert!(notice.expect("notice").contains("symbolic link"));
    }

    #[test]
    fn journal_inherits_restricted_permissions() {
        let temp = tempfile::tempdir().expect("temp");
        let (store, _, _) = ready(temp.path());
        let connection = store.connection();
        connection
            .execute_batch("BEGIN IMMEDIATE; INSERT INTO meta (key, value) VALUES ('probe', 'x');")
            .expect("begin");
        let journal = temp.path().join(format!("{DATABASE_NAME}-journal"));
        let canonical_journal = fs::canonicalize(temp.path())
            .expect("canonical")
            .join(format!("{DATABASE_NAME}-journal"));
        let present = if journal.exists() {
            journal
        } else {
            canonical_journal
        };
        assert!(present.exists(), "journal file was not created");
        assert_eq!(mode(&present), 0o600);
        connection.execute_batch("ROLLBACK;").expect("rollback");
    }

    #[test]
    fn failed_save_leaves_previous_settings() {
        let temp = tempfile::tempdir().expect("temp");
        let (mut store, mut state, _) = ready(temp.path());
        let id = state.allocate_id();
        state.grants.push(Grant {
            id,
            path: "/a".to_owned(),
            created_at_ms: 0,
        });
        store.save(&state).expect("save");
        let mut broken = state.clone();
        let exclusion_id = broken.allocate_id();
        broken.exclusions.push(Exclusion {
            id: exclusion_id,
            grant_id: 9_999,
            relative_path: "x".to_owned(),
        });
        assert!(store.save(&broken).is_err());
        drop(store);
        let (_, reloaded, _) = ready(temp.path());
        assert_eq!(reloaded.grants, state.grants);
        assert!(reloaded.exclusions.is_empty());
    }

    fn schema_1_database(directory: &Path) -> PathBuf {
        DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(directory)
            .expect("mkdir");
        let path = directory.join(DATABASE_NAME);
        let connection = Connection::open(&path).expect("create");
        connection.execute_batch(SCHEMA).expect("schema 1");
        connection
            .pragma_update(None, "application_id", APPLICATION_ID)
            .expect("application id");
        connection
            .pragma_update(None, "user_version", 1)
            .expect("version");
        connection
            .execute_batch(
                "INSERT INTO grants (id, path, created_at_ms) VALUES (1, '/work', 5);
                 INSERT INTO exclusions (id, grant_id, relative_path) VALUES (2, 1, 'node_modules');
                 INSERT INTO meta (key, value) VALUES ('next_id', '3');",
            )
            .expect("rows");
        drop(connection);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod");
        path
    }

    fn header_version(path: &Path) -> i64 {
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .expect("read only")
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("version")
    }

    #[test]
    fn schema_1_settings_are_upgraded_in_place_and_keep_their_data() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        let path = schema_1_database(&directory);
        let (mut store, mut state, _) = ready(&directory);
        assert_eq!(header_version(&path), STORE_SCHEMA_VERSION);
        assert_eq!(state.grants.len(), 1);
        assert_eq!(state.grants[0].path, "/work");
        assert_eq!(state.exclusions[0].relative_path, "node_modules");
        assert!(state.class_exclusions.is_empty());
        assert_eq!(state.next_id(), 3);
        let upgraded: String = store
            .connection()
            .query_row(
                "SELECT value FROM meta WHERE key = 'upgraded_from_schema'",
                [],
                |row| row.get(0),
            )
            .expect("upgrade recorded");
        assert_eq!(upgraded, "1");
        for (grant_id, kind) in [
            (Some(1), "credentialFile"),
            (None, "packageOrBuildDirectory"),
            (None, "kindFromANewerVersion"),
        ] {
            let id = state.allocate_id();
            state.class_exclusions.push(ClassExclusion {
                id,
                grant_id,
                kind: kind.to_owned(),
            });
        }
        store.save(&state).expect("save");
        let duplicate_global = store.connection().execute(
            "INSERT INTO class_exclusions (id, grant_id, kind) VALUES (99, NULL, 'packageOrBuildDirectory')",
            [],
        );
        assert!(duplicate_global.is_err());
        drop(store);
        let (_, reloaded, _) = ready(&directory);
        assert_eq!(reloaded.class_exclusions, state.class_exclusions);
        assert!(reloaded.next_id() > state.class_exclusions.last().map_or(0, |exclusion| exclusion.id));
        let (_, reopened, _) = ready(&directory);
        assert_eq!(reopened, reloaded);
    }

    #[test]
    fn failed_upgrade_rolls_back_and_leaves_schema_1() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = temp.path().join("Custos");
        let path = schema_1_database(&directory);
        Connection::open(&path)
            .expect("open")
            .execute_batch("CREATE TABLE class_exclusions (unrelated TEXT);")
            .expect("conflicting table");
        let reason = refused(&directory);
        assert_eq!(reason, UPGRADE_FAILED);
        assert_eq!(header_version(&path), 1);
        let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).expect("open");
        let grants: i64 = connection
            .query_row("SELECT count(*) FROM grants", [], |row| row.get(0))
            .expect("grants");
        assert_eq!(grants, 1);
        let upgraded: i64 = connection
            .query_row(
                "SELECT count(*) FROM meta WHERE key = 'upgraded_from_schema'",
                [],
                |row| row.get(0),
            )
            .expect("meta");
        assert_eq!(upgraded, 0);
        let index: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name = 'class_exclusions_all_folders'",
                [],
                |row| row.get(0),
            )
            .expect("index");
        assert_eq!(index, 0);
    }

    #[test]
    fn class_exclusions_follow_their_grant_when_it_is_removed() {
        let temp = tempfile::tempdir().expect("temp");
        let (mut store, mut state, _) = ready(temp.path());
        let grant = state.allocate_id();
        state.grants.push(Grant {
            id: grant,
            path: "/a".to_owned(),
            created_at_ms: 0,
        });
        let scoped = state.allocate_id();
        state.class_exclusions.push(ClassExclusion {
            id: scoped,
            grant_id: Some(grant),
            kind: "credentialFile".to_owned(),
        });
        store.save(&state).expect("save");
        let mut orphaned = state.clone();
        orphaned.grants.clear();
        assert!(store.save(&orphaned).is_err());
        drop(store);
        let (_, reloaded, _) = ready(temp.path());
        assert_eq!(reloaded.class_exclusions, state.class_exclusions);
    }
}
