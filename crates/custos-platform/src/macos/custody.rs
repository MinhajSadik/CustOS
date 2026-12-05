use std::ffi::{CStr, CString, OsStr};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use custos_core::FileFingerprint;
use custos_store::{CustodyRecord, CustodyState, ReconcileDecision};
use rustix::fs::{AtFlags, FileType, Mode, OFlags, Stat};
use rustix::io::Errno;

const ATTR_VOL_INFO: u32 = 0x8000_0000;
const ATTR_VOL_CAPABILITIES: u32 = 0x0002_0000;
const VOL_CAPABILITIES_INTERFACES: usize = 1;
const VOL_CAP_INT_RENAME_EXCL: u32 = 0x0008_0000;
const RENAME_EXCL: u32 = 0x0000_0004;
const RENAME_NOFOLLOW_ANY: u32 = 0x0000_0010;
const RENAME_RESOLVE_BENEATH: u32 = 0x0000_0020;
const RENAME_FLAGS: u32 = RENAME_EXCL | RENAME_NOFOLLOW_ANY | RENAME_RESOLVE_BENEATH;
const MAXIMUM_FIXTURE_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustodyError {
    VolumeLacksRenameExcl,
    CrossVolume,
    NotRegularFile,
    IdentityChanged,
    DestinationExists,
    SymlinkRefused,
    Io { code: i32 },
    Message(String),
}

impl CustodyError {
    pub fn explanation(&self) -> String {
        match self {
            Self::VolumeLacksRenameExcl => {
                "This volume does not support exclusive rename, so custody was refused.".to_owned()
            }
            Self::CrossVolume => {
                "The custody folder is on a different volume, so the move was refused.".to_owned()
            }
            Self::NotRegularFile => {
                "The planned path is not a regular file, so the move was refused.".to_owned()
            }
            Self::IdentityChanged => {
                "The file changed between plan and move, so it was skipped.".to_owned()
            }
            Self::DestinationExists => {
                "The custody name is already occupied, so the move was refused.".to_owned()
            }
            Self::SymlinkRefused => {
                "A symbolic link was encountered, so the move was refused.".to_owned()
            }
            Self::Io { code } => format!("The filesystem refused the custody operation (errno {code})."),
            Self::Message(message) => message.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreOutcome {
    Restored(FileFingerprint),
    OccupiedIdentical,
}

pub fn open_directory(path: &Path) -> Result<OwnedFd, CustodyError> {
    let canonical = std::fs::canonicalize(path).map_err(io_error)?;
    rustix::fs::open(
        &canonical,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW_ANY,
        Mode::empty(),
    )
    .map_err(errno_error)
}

fn c_name(name: &str) -> Result<CString, CustodyError> {
    CString::new(name).map_err(|_| CustodyError::Message("The name contains a NUL byte.".to_owned()))
}

fn errno_error(errno: Errno) -> CustodyError {
    match errno {
        Errno::LOOP => CustodyError::SymlinkRefused,
        other => CustodyError::Io {
            code: other.raw_os_error(),
        },
    }
}

fn io_error(error: std::io::Error) -> CustodyError {
    match error.raw_os_error() {
        Some(code) if code == Errno::LOOP.raw_os_error() => CustodyError::SymlinkRefused,
        Some(code) => CustodyError::Io { code },
        None => CustodyError::Message(error.to_string()),
    }
}

fn fingerprint_from_stat(stat: &Stat) -> Result<FileFingerprint, CustodyError> {
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(CustodyError::NotRegularFile);
    }
    Ok(FileFingerprint {
        device: u64::from(stat.st_dev as u32),
        inode: stat.st_ino,
        size: stat.st_size as u64,
        modified_at: stat.st_mtime,
    })
}

pub fn fingerprint_at(directory: BorrowedFd<'_>, name: &str) -> Result<FileFingerprint, CustodyError> {
    let name = c_name(name)?;
    let stat = rustix::fs::statat(directory, OsStr::from_bytes(name.as_bytes()), AtFlags::SYMLINK_NOFOLLOW)
        .map_err(errno_error)?;
    fingerprint_from_stat(&stat)
}

pub fn directory_device(directory: BorrowedFd<'_>) -> Result<u64, CustodyError> {
    let stat = rustix::fs::fstat(directory).map_err(errno_error)?;
    Ok(u64::from(stat.st_dev as u32))
}

pub fn volume_supports_rename_excl(directory: BorrowedFd<'_>) -> Result<bool, CustodyError> {
    let mut request = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: 0,
        volattr: ATTR_VOL_INFO | ATTR_VOL_CAPABILITIES,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let mut buffer = [0u8; 128];
    let status = unsafe {
        libc::fgetattrlist(
            directory.as_raw_fd(),
            (&raw mut request).cast(),
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            0,
        )
    };
    if status != 0 {
        return Err(CustodyError::Io {
            code: std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(0),
        });
    }
    let length = u32::from_ne_bytes(buffer[0..4].try_into().unwrap_or([0; 4])) as usize;
    if length < 4 + 32 || length > buffer.len() {
        return Err(CustodyError::Message(
            "The volume capability reply was truncated.".to_owned(),
        ));
    }
    let caps_offset = 4;
    let interface_index = caps_offset + VOL_CAPABILITIES_INTERFACES * 4;
    let valid_offset = caps_offset + 16;
    let valid_index = valid_offset + VOL_CAPABILITIES_INTERFACES * 4;
    let capabilities = u32::from_ne_bytes(
        buffer
            .get(interface_index..interface_index + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .unwrap_or([0; 4]),
    );
    let valid = u32::from_ne_bytes(
        buffer
            .get(valid_index..valid_index + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .unwrap_or([0; 4]),
    );
    Ok(valid & VOL_CAP_INT_RENAME_EXCL != 0 && capabilities & VOL_CAP_INT_RENAME_EXCL != 0)
}

fn rename_exclusive(
    from_directory: BorrowedFd<'_>,
    from_name: &CStr,
    to_directory: BorrowedFd<'_>,
    to_name: &CStr,
) -> Result<(), CustodyError> {
    let status = unsafe {
        libc::renameatx_np(
            from_directory.as_raw_fd(),
            from_name.as_ptr(),
            to_directory.as_raw_fd(),
            to_name.as_ptr(),
            RENAME_FLAGS,
        )
    };
    if status == 0 {
        return Ok(());
    }
    let error = std::io::Error::last_os_error();
    match error.raw_os_error() {
        Some(code) if code == Errno::EXIST.raw_os_error() => Err(CustodyError::DestinationExists),
        Some(code) if code == Errno::LOOP.raw_os_error() => Err(CustodyError::SymlinkRefused),
        Some(code) if code == Errno::INVAL.raw_os_error() => Err(CustodyError::VolumeLacksRenameExcl),
        Some(code) => Err(CustodyError::Io { code }),
        None => Err(CustodyError::Message(error.to_string())),
    }
}

fn ensure_same_volume(
    source_directory: BorrowedFd<'_>,
    custody_directory: BorrowedFd<'_>,
) -> Result<(), CustodyError> {
    if directory_device(source_directory)? != directory_device(custody_directory)? {
        return Err(CustodyError::CrossVolume);
    }
    Ok(())
}

fn ensure_rename_excl(directory: BorrowedFd<'_>) -> Result<(), CustodyError> {
    if !volume_supports_rename_excl(directory)? {
        return Err(CustodyError::VolumeLacksRenameExcl);
    }
    Ok(())
}

pub fn move_to_custody(
    source_directory: BorrowedFd<'_>,
    source_name: &str,
    custody_directory: BorrowedFd<'_>,
    custody_name: &str,
    expected: &FileFingerprint,
) -> Result<FileFingerprint, CustodyError> {
    ensure_rename_excl(source_directory)?;
    ensure_same_volume(source_directory, custody_directory)?;
    let current = fingerprint_at(source_directory, source_name)?;
    if &current != expected {
        return Err(CustodyError::IdentityChanged);
    }
    let from_name = c_name(source_name)?;
    let to_name = c_name(custody_name)?;
    rename_exclusive(
        source_directory,
        from_name.as_c_str(),
        custody_directory,
        to_name.as_c_str(),
    )?;
    let after = fingerprint_at(custody_directory, custody_name)?;
    if after.identity() != expected.identity()
        || after.size != expected.size
        || after.modified_at != expected.modified_at
    {
        let _ = rename_exclusive(
            custody_directory,
            to_name.as_c_str(),
            source_directory,
            from_name.as_c_str(),
        );
        return Err(CustodyError::IdentityChanged);
    }
    Ok(after)
}

fn open_regular_read(directory: BorrowedFd<'_>, name: &str) -> Result<File, CustodyError> {
    let name = c_name(name)?;
    let fd = rustix::fs::openat(
        directory,
        OsStr::from_bytes(name.as_bytes()),
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(errno_error)?;
    let stat = rustix::fs::fstat(&fd).map_err(errno_error)?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(CustodyError::NotRegularFile);
    }
    if (stat.st_size as u64) > MAXIMUM_FIXTURE_BYTES {
        return Err(CustodyError::Message(
            "The file exceeds the 32 MiB fixture limit.".to_owned(),
        ));
    }
    Ok(File::from(fd))
}

fn contents_identical(
    left_directory: BorrowedFd<'_>,
    left_name: &str,
    right_directory: BorrowedFd<'_>,
    right_name: &str,
) -> Result<bool, CustodyError> {
    let left_stat = {
        let name = c_name(left_name)?;
        rustix::fs::statat(
            left_directory,
            OsStr::from_bytes(name.as_bytes()),
            AtFlags::SYMLINK_NOFOLLOW,
        )
        .map_err(errno_error)?
    };
    let right_stat = {
        let name = c_name(right_name)?;
        rustix::fs::statat(
            right_directory,
            OsStr::from_bytes(name.as_bytes()),
            AtFlags::SYMLINK_NOFOLLOW,
        )
        .map_err(errno_error)?
    };
    if left_stat.st_size != right_stat.st_size {
        return Ok(false);
    }
    if (left_stat.st_size as u64) > MAXIMUM_FIXTURE_BYTES {
        return Err(CustodyError::Message(
            "The file exceeds the 32 MiB fixture limit.".to_owned(),
        ));
    }
    let mut left = open_regular_read(left_directory, left_name)?;
    let mut right = open_regular_read(right_directory, right_name)?;
    let mut left_buf = [0u8; 8192];
    let mut right_buf = [0u8; 8192];
    loop {
        let left_n = left.read(&mut left_buf).map_err(io_error)?;
        let right_n = right.read(&mut right_buf).map_err(io_error)?;
        if left_n != right_n || left_buf[..left_n] != right_buf[..right_n] {
            return Ok(false);
        }
        if left_n == 0 {
            return Ok(true);
        }
    }
}

pub fn restore_from_custody(
    custody_directory: BorrowedFd<'_>,
    custody_name: &str,
    destination_directory: BorrowedFd<'_>,
    destination_name: &str,
    expected: &FileFingerprint,
) -> Result<RestoreOutcome, CustodyError> {
    ensure_rename_excl(custody_directory)?;
    ensure_same_volume(custody_directory, destination_directory)?;
    let current = fingerprint_at(custody_directory, custody_name)?;
    if &current != expected {
        return Err(CustodyError::IdentityChanged);
    }
    let from_name = c_name(custody_name)?;
    let to_name = c_name(destination_name)?;
    match rename_exclusive(
        custody_directory,
        from_name.as_c_str(),
        destination_directory,
        to_name.as_c_str(),
    ) {
        Ok(()) => {
            let after = fingerprint_at(destination_directory, destination_name)?;
            if after.identity() != expected.identity()
                || after.size != expected.size
                || after.modified_at != expected.modified_at
            {
                let _ = rename_exclusive(
                    destination_directory,
                    to_name.as_c_str(),
                    custody_directory,
                    from_name.as_c_str(),
                );
                return Err(CustodyError::IdentityChanged);
            }
            Ok(RestoreOutcome::Restored(after))
        }
        Err(CustodyError::DestinationExists) => {
            if contents_identical(
                custody_directory,
                custody_name,
                destination_directory,
                destination_name,
            )? {
                Ok(RestoreOutcome::OccupiedIdentical)
            } else {
                Err(CustodyError::DestinationExists)
            }
        }
        Err(error) => Err(error),
    }
}

pub fn open_fixture_directory(path: &Path) -> Result<OwnedFd, CustodyError> {
    open_directory(path)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathPresence {
    Absent,
    Matches(FileFingerprint),
    Mismatch,
    NotRegular,
}

pub fn observe_path(
    directory: BorrowedFd<'_>,
    name: &str,
    expected: &FileFingerprint,
) -> Result<PathPresence, CustodyError> {
    let c_name = c_name(name)?;
    let stat = match rustix::fs::statat(
        directory,
        OsStr::from_bytes(c_name.as_bytes()),
        AtFlags::SYMLINK_NOFOLLOW,
    ) {
        Ok(stat) => stat,
        Err(errno) if errno == Errno::NOENT => return Ok(PathPresence::Absent),
        Err(errno) => return Err(errno_error(errno)),
    };
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Ok(PathPresence::NotRegular);
    }
    let current = fingerprint_from_stat(&stat)?;
    if &current == expected {
        Ok(PathPresence::Matches(current))
    } else {
        Ok(PathPresence::Mismatch)
    }
}

pub fn reconcile_interrupted_move(
    record: &CustodyRecord,
    source_directory: BorrowedFd<'_>,
    custody_directory: BorrowedFd<'_>,
) -> Result<(ReconcileDecision, Option<FileFingerprint>), CustodyError> {
    let source = observe_path(source_directory, &record.source_name, &record.fingerprint)?;
    let custody = observe_path(custody_directory, &record.custody_name, &record.fingerprint)?;
    Ok(match record.state {
        CustodyState::Planned => match (&source, &custody) {
            (PathPresence::Matches(_), PathPresence::Absent) => {
                (ReconcileDecision::Keep(CustodyState::Planned), None)
            }
            (PathPresence::Absent, PathPresence::Matches(found)) => {
                (ReconcileDecision::ConfirmCustody, Some(*found))
            }
            (PathPresence::Matches(_), PathPresence::Matches(_)) => (
                ReconcileDecision::Unresolved(
                    "Both the source and custody paths hold the planned identity. Both copies were kept.",
                ),
                None,
            ),
            (PathPresence::Absent, PathPresence::Absent) => (
                ReconcileDecision::Unresolved(
                    "Neither the source nor the custody path holds the planned file.",
                ),
                None,
            ),
            (PathPresence::Mismatch, _) | (_, PathPresence::Mismatch) => (
                ReconcileDecision::Unresolved(
                    "A path holds a different identity than the planned fingerprint.",
                ),
                None,
            ),
            (PathPresence::NotRegular, _) | (_, PathPresence::NotRegular) => (
                ReconcileDecision::Unresolved(
                    "A planned path is no longer a regular file.",
                ),
                None,
            ),
        },
        CustodyState::IntentRecorded => match (&source, &custody) {
            (PathPresence::Matches(_), PathPresence::Absent) => (
                ReconcileDecision::Keep(CustodyState::Planned),
                None,
            ),
            (PathPresence::Absent, PathPresence::Matches(found)) => {
                (ReconcileDecision::ConfirmCustody, Some(*found))
            }
            (PathPresence::Matches(_), PathPresence::Matches(_)) => (
                ReconcileDecision::Unresolved(
                    "Both the source and custody paths hold the intended identity. Both copies were kept.",
                ),
                None,
            ),
            (PathPresence::Absent, PathPresence::Absent) => (
                ReconcileDecision::Unresolved(
                    "Neither the source nor the custody path holds the intended file.",
                ),
                None,
            ),
            (PathPresence::Mismatch, PathPresence::Absent) => (
                ReconcileDecision::Skip(
                    "The source identity changed after intent was recorded. The move was skipped.",
                ),
                None,
            ),
            (_, PathPresence::Mismatch) | (PathPresence::Mismatch, _) => (
                ReconcileDecision::Unresolved(
                    "A path holds a different identity than the intended fingerprint.",
                ),
                None,
            ),
            (PathPresence::NotRegular, _) | (_, PathPresence::NotRegular) => (
                ReconcileDecision::Unresolved(
                    "An intended path is no longer a regular file.",
                ),
                None,
            ),
        },
        CustodyState::CustodyConfirmed => match (&source, &custody) {
            (PathPresence::Absent, PathPresence::Matches(_)) => {
                (ReconcileDecision::Keep(CustodyState::CustodyConfirmed), None)
            }
            (PathPresence::Matches(_), PathPresence::Matches(_)) => (
                ReconcileDecision::Unresolved(
                    "Both the source and custody paths hold the confirmed identity. Both copies were kept.",
                ),
                None,
            ),
            (PathPresence::Absent, PathPresence::Absent) => (
                ReconcileDecision::Unresolved(
                    "Neither the source nor the custody path holds the confirmed file.",
                ),
                None,
            ),
            (PathPresence::Matches(_), PathPresence::Absent) => (
                ReconcileDecision::Unresolved(
                    "Custody is missing and the source path holds the confirmed identity.",
                ),
                None,
            ),
            (PathPresence::Mismatch, _) | (_, PathPresence::Mismatch) => (
                ReconcileDecision::Unresolved(
                    "A path holds a different identity than the confirmed fingerprint.",
                ),
                None,
            ),
            (PathPresence::NotRegular, _) | (_, PathPresence::NotRegular) => (
                ReconcileDecision::Unresolved(
                    "A confirmed path is no longer a regular file.",
                ),
                None,
            ),
        },
        CustodyState::Restored
        | CustodyState::OccupiedIdentical
        | CustodyState::Skipped
        | CustodyState::Refused
        | CustodyState::Unresolved => (ReconcileDecision::Keep(record.state), None),
    })
}

pub fn write_fixture_file(directory: &Path, name: &str, bytes: &[u8]) -> Result<FileFingerprint, CustodyError> {
    if bytes.len() as u64 > MAXIMUM_FIXTURE_BYTES {
        return Err(CustodyError::Message(
            "The fixture exceeds the 32 MiB limit.".to_owned(),
        ));
    }
    let path = directory.join(name);
    let mut file = std::fs::File::create(&path).map_err(io_error)?;
    file.write_all(bytes).map_err(io_error)?;
    file.sync_all().map_err(io_error)?;
    let directory = open_directory(directory)?;
    fingerprint_at(directory.as_fd(), name)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }

    #[test]
    fn apfs_temp_reports_rename_excl() {
        let temp = tempfile::tempdir().expect("temp");
        let directory = open_fixture_directory(temp.path()).expect("open");
        assert!(volume_supports_rename_excl(directory.as_fd()).expect("cap"));
    }

    #[test]
    fn move_and_restore_bind_to_identity() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        let custody = temp.path().join("custody");
        std::fs::create_dir_all(&source).expect("source");
        std::fs::create_dir_all(&custody).expect("custody");
        let fingerprint = write_fixture_file(&source, "item.bin", b"payload").expect("write");
        let source_fd = open_fixture_directory(&source).expect("source fd");
        let custody_fd = open_fixture_directory(&custody).expect("custody fd");
        let moved = move_to_custody(
            source_fd.as_fd(),
            "item.bin",
            custody_fd.as_fd(),
            "held.bin",
            &fingerprint,
        )
        .expect("move");
        assert_eq!(moved.identity(), fingerprint.identity());
        assert!(!source.join("item.bin").exists());
        assert!(custody.join("held.bin").exists());
        let restored = restore_from_custody(
            custody_fd.as_fd(),
            "held.bin",
            source_fd.as_fd(),
            "item.bin",
            &moved,
        )
        .expect("restore");
        assert!(matches!(restored, RestoreOutcome::Restored(_)));
        assert_eq!(std::fs::read(source.join("item.bin")).expect("read"), b"payload");
        let _ = now_ms();
    }

    #[test]
    fn replaced_entry_between_plan_and_move_is_skipped() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        let custody = temp.path().join("custody");
        std::fs::create_dir_all(&source).expect("source");
        std::fs::create_dir_all(&custody).expect("custody");
        let planned = write_fixture_file(&source, "item.bin", b"original").expect("write");
        std::fs::remove_file(source.join("item.bin")).expect("remove");
        write_fixture_file(&source, "item.bin", b"replaced").expect("rewrite");
        let source_fd = open_fixture_directory(&source).expect("source fd");
        let custody_fd = open_fixture_directory(&custody).expect("custody fd");
        let error = move_to_custody(
            source_fd.as_fd(),
            "item.bin",
            custody_fd.as_fd(),
            "held.bin",
            &planned,
        )
        .expect_err("must skip");
        assert_eq!(error, CustodyError::IdentityChanged);
        assert!(source.join("item.bin").exists());
        assert!(!custody.join("held.bin").exists());
    }

    #[test]
    fn symlink_swap_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        let custody = temp.path().join("custody");
        let outside = temp.path().join("outside");
        std::fs::create_dir_all(&source).expect("source");
        std::fs::create_dir_all(&custody).expect("custody");
        std::fs::create_dir_all(&outside).expect("outside");
        let planned = write_fixture_file(&source, "item.bin", b"original").expect("write");
        write_fixture_file(&outside, "other.bin", b"other").expect("outside");
        std::fs::remove_file(source.join("item.bin")).expect("remove");
        symlink(outside.join("other.bin"), source.join("item.bin")).expect("symlink");
        let source_fd = open_fixture_directory(&source).expect("source fd");
        let custody_fd = open_fixture_directory(&custody).expect("custody fd");
        let error = move_to_custody(
            source_fd.as_fd(),
            "item.bin",
            custody_fd.as_fd(),
            "held.bin",
            &planned,
        )
        .expect_err("must refuse");
        assert!(
            matches!(
                error,
                CustodyError::NotRegularFile | CustodyError::SymlinkRefused | CustodyError::IdentityChanged
            ),
            "{error:?}"
        );
        assert!(!custody.join("held.bin").exists());
    }

    #[test]
    fn cross_volume_custody_target_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        std::fs::create_dir_all(&source).expect("source");
        let fingerprint = write_fixture_file(&source, "item.bin", b"payload").expect("write");
        let source_fd = open_fixture_directory(&source).expect("source fd");
        let other = Path::new("/System/Volumes/VM");
        let custody_fd = open_fixture_directory(other).expect("other volume");
        assert_ne!(
            directory_device(source_fd.as_fd()).expect("src"),
            directory_device(custody_fd.as_fd()).expect("dst")
        );
        let error = move_to_custody(
            source_fd.as_fd(),
            "item.bin",
            custody_fd.as_fd(),
            "held.bin",
            &fingerprint,
        )
        .expect_err("must refuse");
        assert_eq!(error, CustodyError::CrossVolume);
        assert!(source.join("item.bin").exists());
    }

    #[test]
    fn restore_reports_occupied_identical_content() {
        let temp = tempfile::tempdir().expect("temp");
        let source = temp.path().join("source");
        let custody = temp.path().join("custody");
        std::fs::create_dir_all(&source).expect("source");
        std::fs::create_dir_all(&custody).expect("custody");
        let fingerprint = write_fixture_file(&source, "item.bin", b"same-bytes").expect("write");
        let source_fd = open_fixture_directory(&source).expect("source fd");
        let custody_fd = open_fixture_directory(&custody).expect("custody fd");
        let moved = move_to_custody(
            source_fd.as_fd(),
            "item.bin",
            custody_fd.as_fd(),
            "held.bin",
            &fingerprint,
        )
        .expect("move");
        write_fixture_file(&source, "item.bin", b"same-bytes").expect("regenerate");
        let outcome = restore_from_custody(
            custody_fd.as_fd(),
            "held.bin",
            source_fd.as_fd(),
            "item.bin",
            &moved,
        )
        .expect("restore");
        assert_eq!(outcome, RestoreOutcome::OccupiedIdentical);
        assert!(custody.join("held.bin").exists());
    }
}
