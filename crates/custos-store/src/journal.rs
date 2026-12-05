use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde::Serialize;
use thiserror::Error;

use custos_core::FileFingerprint;

pub const JOURNAL_SCHEMA_VERSION: i64 = 1;
pub const JOURNAL_APPLICATION_ID: i64 = 0x4375_734a;
pub const JOURNAL_DATABASE_NAME: &str = "custody-journal.sqlite3";

const SCHEMA: &str = "
CREATE TABLE custody_items (
    id INTEGER PRIMARY KEY,
    state TEXT NOT NULL,
    source_parent TEXT NOT NULL,
    source_name TEXT NOT NULL,
    custody_parent TEXT NOT NULL,
    custody_name TEXT NOT NULL,
    device INTEGER NOT NULL,
    inode INTEGER NOT NULL,
    size INTEGER NOT NULL,
    modified_at INTEGER NOT NULL,
    reason TEXT,
    updated_at_ms INTEGER NOT NULL
) STRICT;
";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CustodyState {
    Planned,
    IntentRecorded,
    CustodyConfirmed,
    Restored,
    OccupiedIdentical,
    Skipped,
    Refused,
    Unresolved,
}

impl CustodyState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::IntentRecorded => "intent_recorded",
            Self::CustodyConfirmed => "custody_confirmed",
            Self::Restored => "restored",
            Self::OccupiedIdentical => "occupied_identical",
            Self::Skipped => "skipped",
            Self::Refused => "refused",
            Self::Unresolved => "unresolved",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "planned" => Some(Self::Planned),
            "intent_recorded" => Some(Self::IntentRecorded),
            "custody_confirmed" => Some(Self::CustodyConfirmed),
            "restored" => Some(Self::Restored),
            "occupied_identical" => Some(Self::OccupiedIdentical),
            "skipped" => Some(Self::Skipped),
            "refused" => Some(Self::Refused),
            "unresolved" => Some(Self::Unresolved),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustodyRecord {
    pub id: i64,
    pub state: CustodyState,
    pub source_parent: String,
    pub source_name: String,
    pub custody_parent: String,
    pub custody_name: String,
    pub fingerprint: FileFingerprint,
    pub reason: Option<String>,
    pub updated_at_ms: i64,
}

#[derive(Debug, Error)]
pub enum JournalError {
    #[error("custody journal error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("{0}")]
    Message(String),
}

#[derive(Debug)]
pub struct CustodyJournal {
    connection: Connection,
    path: PathBuf,
}

fn system_message(prefix: &str, errno: Errno) -> JournalError {
    JournalError::Message(format!("{prefix} (system code {}).", errno.raw_os_error()))
}

#[cfg(target_os = "macos")]
fn directory_open_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW_ANY
}

#[cfg(not(target_os = "macos"))]
fn directory_open_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW
}

fn open_journal_directory(directory: &Path) -> Result<(PathBuf, OwnedFd), JournalError> {
    std::fs::create_dir_all(directory).map_err(|error| {
        JournalError::Message(format!("could not create journal folder: {error}"))
    })?;
    let canonical = std::fs::canonicalize(directory).map_err(|error| {
        JournalError::Message(format!("could not resolve journal folder: {error}"))
    })?;
    rustix::fs::chmod(&canonical, Mode::from_raw_mode(0o700)).map_err(|errno| {
        system_message("Custos could not restrict the custody journal folder", errno)
    })?;
    let descriptor = rustix::fs::open(&canonical, directory_open_flags(), Mode::empty()).map_err(
        |errno| {
            if errno == Errno::LOOP {
                JournalError::Message(
                    "The custody journal folder is a symbolic link. Custos will not follow it."
                        .to_owned(),
                )
            } else {
                system_message("Custos could not open the custody journal folder", errno)
            }
        },
    )?;
    let stat = rustix::fs::fstat(&descriptor)
        .map_err(|errno| system_message("Custos could not check the custody journal folder", errno))?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::Directory {
        return Err(JournalError::Message(
            "The custody journal folder is not a directory.".to_owned(),
        ));
    }
    Ok((canonical, descriptor))
}

fn create_exclusive_journal_file(folder: &OwnedFd) -> Result<(), JournalError> {
    match rustix::fs::statat(folder, JOURNAL_DATABASE_NAME, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) if FileType::from_raw_mode(stat.st_mode) == FileType::Symlink => {
            Err(JournalError::Message(
                "The custody journal is a symbolic link. Custos will not follow it.".to_owned(),
            ))
        }
        Ok(_) => Err(JournalError::Message(
            "The custody journal already exists. A disposable journal must be created exclusively."
                .to_owned(),
        )),
        Err(Errno::NOENT) => {
            let created = rustix::fs::openat(
                folder,
                JOURNAL_DATABASE_NAME,
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
                Mode::from_raw_mode(0o600),
            )
            .map_err(|errno| {
                if errno == Errno::LOOP {
                    JournalError::Message(
                        "The custody journal is a symbolic link. Custos will not follow it."
                            .to_owned(),
                    )
                } else {
                    system_message("Custos could not create the custody journal", errno)
                }
            })?;
            drop(created);
            Ok(())
        }
        Err(errno) => Err(system_message(
            "Custos could not check the custody journal",
            errno,
        )),
    }
}

fn journal_still_regular(folder: &OwnedFd) -> Result<(), JournalError> {
    let stat = rustix::fs::statat(folder, JOURNAL_DATABASE_NAME, AtFlags::SYMLINK_NOFOLLOW).map_err(
        |errno| {
            if errno == Errno::LOOP {
                JournalError::Message(
                    "The custody journal is a symbolic link. Custos will not follow it.".to_owned(),
                )
            } else {
                system_message("Custos could not re-check the custody journal", errno)
            }
        },
    )?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(JournalError::Message(
            "The custody journal is not a regular file. It was left unchanged.".to_owned(),
        ));
    }
    Ok(())
}

fn configure(connection: &Connection) -> Result<(), JournalError> {
    connection.busy_timeout(Duration::from_secs(2))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    connection.pragma_update(None, "secure_delete", true)?;
    connection.pragma_update(None, "synchronous", "FULL")?;
    connection.pragma_update(None, "fullfsync", true)?;
    Ok(())
}

fn map_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<CustodyRecord> {
    let state_text: String = row.get(1)?;
    let state = CustodyState::parse(&state_text).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            1,
            rusqlite::types::Type::Text,
            Box::new(JournalError::Message(format!(
                "unknown custody state {state_text}"
            ))),
        )
    })?;
    Ok(CustodyRecord {
        id: row.get(0)?,
        state,
        source_parent: row.get(2)?,
        source_name: row.get(3)?,
        custody_parent: row.get(4)?,
        custody_name: row.get(5)?,
        fingerprint: FileFingerprint {
            device: row.get::<_, i64>(6)? as u64,
            inode: row.get::<_, i64>(7)? as u64,
            size: row.get::<_, i64>(8)? as u64,
            modified_at: row.get(9)?,
        },
        reason: row.get(10)?,
        updated_at_ms: row.get(11)?,
    })
}

impl CustodyJournal {
    pub fn create_disposable(directory: &Path) -> Result<Self, JournalError> {
        let (canonical, folder) = open_journal_directory(directory)?;
        create_exclusive_journal_file(&folder)?;
        Self::finish_new(canonical, &folder)
    }

    pub fn open_or_create(directory: &Path) -> Result<Self, JournalError> {
        let (canonical, folder) = open_journal_directory(directory)?;
        match rustix::fs::statat(&folder, JOURNAL_DATABASE_NAME, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) if FileType::from_raw_mode(stat.st_mode) == FileType::Symlink => {
                Err(JournalError::Message(
                    "The custody journal is a symbolic link. Custos will not follow it.".to_owned(),
                ))
            }
            Ok(stat) if FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile => {
                Self::open_existing(canonical, &folder)
            }
            Ok(_) => Err(JournalError::Message(
                "The custody journal is not a regular file. It was left unchanged.".to_owned(),
            )),
            Err(Errno::NOENT) => {
                create_exclusive_journal_file(&folder)?;
                Self::finish_new(canonical, &folder)
            }
            Err(errno) => Err(system_message(
                "Custos could not check the custody journal",
                errno,
            )),
        }
    }

    fn finish_new(canonical: PathBuf, folder: &OwnedFd) -> Result<Self, JournalError> {
        journal_still_regular(folder)?;
        let path = canonical.join(JOURNAL_DATABASE_NAME);
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NOFOLLOW
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_EXRESCODE;
        let mut connection = Connection::open_with_flags(&path, flags)?;
        journal_still_regular(folder)?;
        configure(&connection)?;
        let application_id: i64 = connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
        let user_version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let tables: i64 =
            connection.query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get(0))?;
        if application_id != 0 || user_version != 0 || tables != 0 {
            return Err(JournalError::Message(
                "The custody journal was not empty after exclusive create. It was left unchanged."
                    .to_owned(),
            ));
        }
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Exclusive)?;
        transaction.execute_batch(SCHEMA)?;
        transaction.pragma_update(None, "application_id", JOURNAL_APPLICATION_ID)?;
        transaction.pragma_update(None, "user_version", JOURNAL_SCHEMA_VERSION)?;
        transaction.commit()?;
        journal_still_regular(folder)?;
        Ok(Self { connection, path })
    }

    fn open_existing(canonical: PathBuf, folder: &OwnedFd) -> Result<Self, JournalError> {
        journal_still_regular(folder)?;
        let path = canonical.join(JOURNAL_DATABASE_NAME);
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_NOFOLLOW
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_EXRESCODE;
        let connection = Connection::open_with_flags(&path, flags)?;
        journal_still_regular(folder)?;
        configure(&connection)?;
        let application_id: i64 = connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
        let user_version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if application_id != JOURNAL_APPLICATION_ID || user_version != JOURNAL_SCHEMA_VERSION {
            return Err(JournalError::Message(
                "The custody journal is not a Custos custody journal. It was left unchanged."
                    .to_owned(),
            ));
        }
        Ok(Self { connection, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn plan(
        &mut self,
        source_parent: &str,
        source_name: &str,
        custody_parent: &str,
        custody_name: &str,
        fingerprint: FileFingerprint,
        now_ms: i64,
    ) -> Result<i64, JournalError> {
        self.connection.execute(
            "INSERT INTO custody_items (
                state, source_parent, source_name, custody_parent, custody_name,
                device, inode, size, modified_at, reason, updated_at_ms
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, ?10)",
            params![
                CustodyState::Planned.as_str(),
                source_parent,
                source_name,
                custody_parent,
                custody_name,
                fingerprint.device as i64,
                fingerprint.inode as i64,
                fingerprint.size as i64,
                fingerprint.modified_at,
                now_ms,
            ],
        )?;
        Ok(self.connection.last_insert_rowid())
    }

    pub fn record_intent(&mut self, id: i64, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::IntentRecorded, None, now_ms)
    }

    pub fn confirm_custody(
        &mut self,
        id: i64,
        fingerprint: FileFingerprint,
        now_ms: i64,
    ) -> Result<(), JournalError> {
        let changed = self.connection.execute(
            "UPDATE custody_items SET
                state = ?1,
                device = ?2,
                inode = ?3,
                size = ?4,
                modified_at = ?5,
                reason = NULL,
                updated_at_ms = ?6
             WHERE id = ?7",
            params![
                CustodyState::CustodyConfirmed.as_str(),
                fingerprint.device as i64,
                fingerprint.inode as i64,
                fingerprint.size as i64,
                fingerprint.modified_at,
                now_ms,
                id,
            ],
        )?;
        if changed != 1 {
            return Err(JournalError::Message(format!(
                "custody item {id} was not updated"
            )));
        }
        Ok(())
    }

    pub fn mark_restored(&mut self, id: i64, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Restored, None, now_ms)
    }

    pub fn mark_occupied_identical(&mut self, id: i64, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(
            id,
            CustodyState::OccupiedIdentical,
            Some("The destination name is occupied by identical content. Custody was kept."),
            now_ms,
        )
    }

    pub fn mark_skipped(&mut self, id: i64, reason: &str, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Skipped, Some(reason), now_ms)
    }

    pub fn mark_refused(&mut self, id: i64, reason: &str, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Refused, Some(reason), now_ms)
    }

    pub fn mark_unresolved(&mut self, id: i64, reason: &str, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Unresolved, Some(reason), now_ms)
    }

    pub fn apply_reconcile(
        &mut self,
        id: i64,
        decision: ReconcileDecision,
        fingerprint: Option<FileFingerprint>,
        now_ms: i64,
    ) -> Result<(), JournalError> {
        match decision {
            ReconcileDecision::Keep(state) => self.set_state(id, state, None, now_ms),
            ReconcileDecision::ConfirmCustody => {
                let fingerprint = fingerprint.ok_or_else(|| {
                    JournalError::Message("custody confirm requires a fingerprint".to_owned())
                })?;
                self.confirm_custody(id, fingerprint, now_ms)
            }
            ReconcileDecision::Unresolved(reason) => self.mark_unresolved(id, reason, now_ms),
            ReconcileDecision::Skip(reason) => self.mark_skipped(id, reason, now_ms),
        }
    }

    pub fn get(&self, id: i64) -> Result<Option<CustodyRecord>, JournalError> {
        self.connection
            .query_row(
                "SELECT id, state, source_parent, source_name, custody_parent, custody_name,
                        device, inode, size, modified_at, reason, updated_at_ms
                 FROM custody_items WHERE id = ?1",
                params![id],
                map_record,
            )
            .optional()
            .map_err(JournalError::from)
    }

    pub fn list_reconcilable(&self) -> Result<Vec<CustodyRecord>, JournalError> {
        self.list_where("state IN ('planned', 'intent_recorded', 'custody_confirmed')")
    }

    pub fn list_all(&self) -> Result<Vec<CustodyRecord>, JournalError> {
        self.list_where("1 = 1")
    }

    fn list_where(&self, predicate: &str) -> Result<Vec<CustodyRecord>, JournalError> {
        let sql = format!(
            "SELECT id, state, source_parent, source_name, custody_parent, custody_name,
                    device, inode, size, modified_at, reason, updated_at_ms
             FROM custody_items
             WHERE {predicate}
             ORDER BY id ASC"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map([], map_record)?;
        let mut records = Vec::new();
        for row in rows {
            records.push(row?);
        }
        Ok(records)
    }

    fn set_state(
        &mut self,
        id: i64,
        state: CustodyState,
        reason: Option<&str>,
        now_ms: i64,
    ) -> Result<(), JournalError> {
        let changed = self.connection.execute(
            "UPDATE custody_items SET state = ?1, reason = ?2, updated_at_ms = ?3 WHERE id = ?4",
            params![state.as_str(), reason, now_ms, id],
        )?;
        if changed != 1 {
            return Err(JournalError::Message(format!(
                "custody item {id} was not updated"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileDecision {
    Keep(CustodyState),
    ConfirmCustody,
    Unresolved(&'static str),
    Skip(&'static str),
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::fs;

    #[test]
    fn disposable_journal_records_plan_and_transitions() {
        let folder = tempfile::tempdir().expect("temp");
        let mut journal = CustodyJournal::create_disposable(folder.path()).expect("journal");
        let fingerprint = FileFingerprint {
            device: 1,
            inode: 2,
            size: 3,
            modified_at: 4,
        };
        let id = journal
            .plan("/src", "a", "/custody", "a", fingerprint, 10)
            .expect("plan");
        let planned = journal.get(id).expect("get").expect("row");
        assert_eq!(planned.state, CustodyState::Planned);
        journal.record_intent(id, 11).expect("intent");
        journal
            .confirm_custody(id, fingerprint, 12)
            .expect("confirm");
        assert_eq!(
            journal.get(id).expect("get").expect("row").state,
            CustodyState::CustodyConfirmed
        );
        journal.mark_restored(id, 13).expect("restored");
        assert_eq!(
            journal.get(id).expect("get").expect("row").state,
            CustodyState::Restored
        );
        let mode = fs::metadata(journal.path()).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let app: i64 = journal
            .connection
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .expect("app id");
        assert_eq!(app, JOURNAL_APPLICATION_ID);
    }

    #[test]
    fn symlink_to_another_database_is_refused() {
        let folder = tempfile::tempdir().expect("temp");
        let foreign = folder.path().join("custos.sqlite3");
        let connection = Connection::open(&foreign).expect("foreign");
        connection
            .pragma_update(None, "application_id", 0x4375_7374i64)
            .expect("app");
        drop(connection);
        symlink(&foreign, folder.path().join(JOURNAL_DATABASE_NAME)).expect("symlink");
        let error = CustodyJournal::create_disposable(folder.path()).expect_err("must refuse");
        assert!(
            error.to_string().contains("symbolic link")
                || error.to_string().contains("already exists"),
            "{error}"
        );
        let app: i64 = Connection::open(&foreign)
            .expect("reopen")
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .expect("app");
        assert_eq!(app, 0x4375_7374);
    }

    #[test]
    fn existing_journal_file_is_refused() {
        let folder = tempfile::tempdir().expect("temp");
        fs::write(folder.path().join(JOURNAL_DATABASE_NAME), b"occupied").expect("write");
        let error = CustodyJournal::create_disposable(folder.path()).expect_err("must refuse");
        assert!(error.to_string().contains("already exists"), "{error}");
    }
}
