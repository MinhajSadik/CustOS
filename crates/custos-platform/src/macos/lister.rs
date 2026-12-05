use std::ffi::CStr;
use std::fs;
use std::os::fd::{AsFd, OwnedFd};

use custos_core::{
    BlockSharing, Capability, CatalogEntry, CoverageGap, CoverageNote, DirectoryJob, EntryKind, FileIdentity,
    RootState,
};
use custos_scan::{CancelToken, DirectoryPage, PreparedRoot};
use rustix::fs::{Access, AtFlags, Dir, FileType, Mode, OFlags, Stat};
use rustix::io::Errno;

const DARWIN_O_RESOLVE_BENEATH: u32 = 0x0000_1000;
const DARWIN_ENOTCAPABLE: i32 = 107;
const CANCEL_CHECK_INTERVAL: usize = 256;

#[derive(Debug)]
pub struct MacRoot {
    descriptor: OwnedFd,
}

fn identity(stat: &Stat) -> FileIdentity {
    FileIdentity {
        device: u64::from(stat.st_dev as u32),
        inode: stat.st_ino,
    }
}

fn kind(stat: &Stat) -> EntryKind {
    match FileType::from_raw_mode(stat.st_mode) {
        FileType::RegularFile => EntryKind::Regular,
        FileType::Directory => EntryKind::Directory,
        FileType::Symlink => EntryKind::Symlink,
        _ => EntryKind::Other,
    }
}

fn root_open_flags() -> OFlags {
    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW_ANY
}

pub(crate) fn open_canonical_root(resolved: &str) -> Result<OwnedFd, CoverageGap> {
    rustix::fs::open(resolved, root_open_flags(), Mode::empty()).map_err(|errno| {
        if errno == Errno::NOTDIR {
            CoverageGap::NotDirectory
        } else {
            CoverageGap::RootUnavailable {
                code: errno.raw_os_error(),
            }
        }
    })
}

fn descent_open_flags() -> OFlags {
    root_open_flags() | OFlags::from_bits_retain(DARWIN_O_RESOLVE_BENEATH)
}

fn errno_code(error: &std::io::Error) -> i32 {
    error.raw_os_error().unwrap_or(0)
}

pub(crate) fn prepare_root(path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
    let listed = fs::symlink_metadata(path).map_err(|error| CoverageGap::RootUnavailable {
        code: errno_code(&error),
    })?;
    let canonical = fs::canonicalize(path).map_err(|error| CoverageGap::RootUnavailable {
        code: errno_code(&error),
    })?;
    let resolved = canonical
        .to_str()
        .map(str::to_owned)
        .ok_or(CoverageGap::RootUnavailable {
            code: Errno::ILSEQ.raw_os_error(),
        })?;
    let mut notes = Vec::new();
    if listed.file_type().is_symlink() {
        notes.push(CoverageNote::RootSymlinkFollowed {
            resolved_path: resolved.clone(),
        });
    }
    let descriptor = open_canonical_root(&resolved)?;
    if !escape_is_refused(&descriptor) {
        return Err(CoverageGap::ContainmentUnavailable);
    }
    let opened = rustix::fs::fstat(&descriptor).map_err(|errno| CoverageGap::RootUnavailable {
        code: errno.raw_os_error(),
    })?;
    if kind(&opened) != EntryKind::Directory {
        return Err(CoverageGap::NotDirectory);
    }
    let root_identity = identity(&opened);
    let access = effective_access(&descriptor);
    let name = if resolved == "/" {
        "/".to_owned()
    } else {
        resolved.rsplit('/').next().unwrap_or(&resolved).to_owned()
    };
    Ok(PreparedRoot {
        handle: MacRoot { descriptor },
        resolved_path: resolved,
        job: DirectoryJob {
            relative_path: String::new(),
            depth: 0,
            identity: root_identity,
        },
        entry: CatalogEntry {
            relative_path: String::new(),
            name,
            identity: root_identity,
            kind: EntryKind::Directory,
            logical_bytes: 0,
            allocated_bytes: None,
            link_count: u64::from(opened.st_nlink),
            modified_at: Some(opened.st_mtime as i64),
            changed_at: Some(opened.st_ctime as i64),
            depth: 0,
            sharing: BlockSharing::default(),
        },
        notes,
        state: RootState {
            identity: root_identity,
            permissions: u32::from(opened.st_mode) & 0o7777,
            owner: opened.st_uid,
            group: opened.st_gid,
            effective_access: access,
        },
    })
}

fn effective_access(directory: &OwnedFd) -> u8 {
    [
        (Access::READ_OK, RootState::READ),
        (Access::WRITE_OK, RootState::WRITE),
        (Access::EXEC_OK, RootState::SEARCH),
    ]
    .into_iter()
    .filter(|(access, _)| rustix::fs::accessat(directory, ".", *access, AtFlags::EACCESS).is_ok())
    .fold(0, |granted, (_, bit)| granted | bit)
}

pub(crate) fn containment_from_escape_attempt(attempt: Result<OwnedFd, Errno>) -> bool {
    matches!(attempt, Err(errno) if errno.raw_os_error() == DARWIN_ENOTCAPABLE)
}

fn escape_is_refused(directory: &OwnedFd) -> bool {
    containment_from_escape_attempt(rustix::fs::openat(
        directory.as_fd(),
        "..",
        descent_open_flags(),
        Mode::empty(),
    ))
}

pub fn containment_capability() -> Capability {
    let probe = std::env::temp_dir();
    let refused = probe
        .to_str()
        .and_then(|path| {
            rustix::fs::open(
                path,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .ok()
        })
        .is_some_and(|directory| escape_is_refused(&directory));
    if refused {
        Capability::available(
            "Symbolic-link containment",
            "Folders are opened relative to the granted folder with O_NOFOLLOW_ANY and O_RESOLVE_BENEATH, and an escape attempt is refused.",
        )
    } else {
        Capability::unavailable(
            "Symbolic-link containment",
            "This Mac did not refuse an escape from a folder, so Custos will not scan.",
        )
    }
}

fn open_job(root: &MacRoot, job: &DirectoryJob) -> Result<OwnedFd, CoverageGap> {
    let target = if job.relative_path.is_empty() {
        "."
    } else {
        job.relative_path.as_str()
    };
    rustix::fs::openat(
        root.descriptor.as_fd(),
        target,
        descent_open_flags(),
        Mode::empty(),
    )
    .map_err(|errno| {
        let path = job.relative_path.clone();
        match errno {
            Errno::LOOP => CoverageGap::DescentRefused { path },
            Errno::ACCESS | Errno::PERM => CoverageGap::AccessDenied { path },
            other if other.raw_os_error() == DARWIN_ENOTCAPABLE => CoverageGap::DescentRefused { path },
            other => CoverageGap::ListingFailed {
                path,
                code: other.raw_os_error(),
            },
        }
    })
}

fn child_relative(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}

fn is_dot_or_dot_dot(name: &CStr) -> bool {
    matches!(name.to_bytes(), b"." | b"..")
}

pub(crate) fn list(root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
    let descriptor = match open_job(root, job) {
        Ok(descriptor) => descriptor,
        Err(gap) => return DirectoryPage::gap(gap),
    };
    let opened = match rustix::fs::fstat(&descriptor) {
        Ok(opened) => opened,
        Err(errno) => {
            return DirectoryPage::gap(CoverageGap::ListingFailed {
                path: job.relative_path.clone(),
                code: errno.raw_os_error(),
            });
        }
    };
    if identity(&opened) != job.identity {
        return DirectoryPage::gap(CoverageGap::IdentityChanged {
            path: job.relative_path.clone(),
        });
    }
    let mut directory = match Dir::new(descriptor) {
        Ok(directory) => directory,
        Err(errno) => {
            return DirectoryPage::gap(CoverageGap::ListingFailed {
                path: job.relative_path.clone(),
                code: errno.raw_os_error(),
            });
        }
    };
    let mut page = DirectoryPage::default();
    let mut stat_failure: Option<i32> = None;
    let mut unreadable_name = false;
    let mut seen = 0usize;
    loop {
        seen += 1;
        if seen.is_multiple_of(CANCEL_CHECK_INTERVAL) && cancel.is_cancelled() {
            page.gaps.push(CoverageGap::Cancelled);
            break;
        }
        let item = match directory.read() {
            None => break,
            Some(Ok(item)) => item,
            Some(Err(errno)) => {
                page.gaps.push(CoverageGap::ListingFailed {
                    path: job.relative_path.clone(),
                    code: errno.raw_os_error(),
                });
                break;
            }
        };
        let name = item.file_name();
        if name.to_bytes().is_empty() || is_dot_or_dot_dot(name) {
            continue;
        }
        let child = {
            let directory_fd = match directory.fd() {
                Ok(fd) => fd,
                Err(errno) => {
                    page.gaps.push(CoverageGap::ListingFailed {
                        path: job.relative_path.clone(),
                        code: errno.raw_os_error(),
                    });
                    break;
                }
            };
            rustix::fs::statat(directory_fd, name, AtFlags::SYMLINK_NOFOLLOW)
        };
        let child = match child {
            Ok(child) => child,
            Err(errno) => {
                stat_failure = Some(errno.raw_os_error());
                continue;
            }
        };
        let sharing = if FileType::from_raw_mode(child.st_mode) != FileType::RegularFile {
            BlockSharing::default()
        } else if child.st_blocks <= 0 {
            BlockSharing::none_allocated()
        } else {
            match directory.fd() {
                Ok(directory_fd) => super::attributes::block_sharing(directory_fd, name, child.st_ino),
                Err(_) => BlockSharing::default(),
            }
        };
        let Ok(name) = name.to_str() else {
            unreadable_name = true;
            continue;
        };
        let entry_kind = kind(&child);
        let relative = child_relative(&job.relative_path, name);
        let child_identity = identity(&child);
        let regular = entry_kind == EntryKind::Regular;
        page.entries.push(CatalogEntry {
            relative_path: relative.clone(),
            name: name.to_owned(),
            identity: child_identity,
            kind: entry_kind,
            logical_bytes: if regular { child.st_size } else { 0 },
            allocated_bytes: if regular && child.st_blocks >= 0 {
                Some(child.st_blocks.saturating_mul(512))
            } else {
                None
            },
            link_count: u64::from(child.st_nlink),
            modified_at: Some(child.st_mtime as i64),
            changed_at: Some(child.st_ctime as i64),
            depth: job.depth + 1,
            sharing,
        });
        if entry_kind == EntryKind::Directory {
            if child.st_dev != opened.st_dev {
                page.gaps.push(CoverageGap::VolumeBoundary { path: relative });
            } else {
                page.descent.push(DirectoryJob {
                    relative_path: relative,
                    depth: job.depth + 1,
                    identity: child_identity,
                });
            }
        }
    }
    if unreadable_name {
        page.gaps.push(CoverageGap::UnreadableName {
            parent_path: job.relative_path.clone(),
        });
    }
    if let Some(code) = stat_failure {
        page.gaps.push(CoverageGap::ListingFailed {
            path: job.relative_path.clone(),
            code,
        });
    }
    page
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::*;

    fn job_for(root: &PreparedRoot<MacRoot>, relative: &str, depth: u32) -> DirectoryJob {
        let stat = rustix::fs::statat(
            root.handle.descriptor.as_fd(),
            relative,
            AtFlags::SYMLINK_NOFOLLOW,
        )
        .expect("stat child");
        DirectoryJob {
            relative_path: relative.to_owned(),
            depth,
            identity: identity(&stat),
        }
    }

    #[test]
    fn replaced_directory_is_reported_as_identity_change() {
        let temp = tempfile::tempdir().expect("temp");
        fs::create_dir_all(temp.path().join("a")).expect("mkdir");
        fs::write(temp.path().join("a/inside"), b"x").expect("write");
        let root = prepare_root(temp.path().to_str().expect("utf8")).expect("root");
        let job = job_for(&root, "a", 1);
        fs::rename(temp.path().join("a"), temp.path().join("moved")).expect("rename");
        fs::create_dir(temp.path().join("a")).expect("replacement");
        let page = list(&root.handle, &job, &CancelToken::new());
        assert_eq!(
            page.gaps,
            vec![CoverageGap::IdentityChanged { path: "a".to_owned() }]
        );
        assert!(page.entries.is_empty());
    }

    #[test]
    fn intermediate_symlink_swap_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let outside = tempfile::tempdir().expect("outside");
        fs::create_dir_all(temp.path().join("a/b")).expect("mkdir");
        fs::create_dir_all(outside.path().join("b")).expect("outside dir");
        fs::write(outside.path().join("b/secret"), b"outside").expect("write");
        let root = prepare_root(temp.path().to_str().expect("utf8")).expect("root");
        let job = job_for(&root, "a/b", 2);
        fs::rename(temp.path().join("a"), temp.path().join("a-moved")).expect("rename");
        symlink(outside.path(), temp.path().join("a")).expect("symlink");
        let page = list(&root.handle, &job, &CancelToken::new());
        assert_eq!(
            page.gaps,
            vec![CoverageGap::DescentRefused {
                path: "a/b".to_owned()
            }]
        );
        assert!(page.entries.is_empty());
    }

    #[test]
    fn crafted_parent_traversal_cannot_escape_the_root() {
        let temp = tempfile::tempdir().expect("temp");
        fs::create_dir_all(temp.path().join("inner")).expect("mkdir");
        let root = prepare_root(temp.path().join("inner").to_str().expect("utf8")).expect("root");
        let parent = fs::metadata(temp.path()).expect("parent");
        let job = DirectoryJob {
            relative_path: "..".to_owned(),
            depth: 1,
            identity: FileIdentity {
                device: std::os::unix::fs::MetadataExt::dev(&parent) as u64,
                inode: std::os::unix::fs::MetadataExt::ino(&parent),
            },
        };
        let page = list(&root.handle, &job, &CancelToken::new());
        assert_eq!(
            page.gaps,
            vec![CoverageGap::DescentRefused {
                path: "..".to_owned()
            }]
        );
    }

    #[test]
    fn swapped_ancestor_of_the_canonical_root_is_refused() {
        let temp = tempfile::tempdir().expect("temp");
        let outside = tempfile::tempdir().expect("outside");
        fs::create_dir_all(temp.path().join("a/b")).expect("mkdir");
        fs::create_dir_all(outside.path().join("b")).expect("outside dir");
        fs::write(outside.path().join("b/secret"), b"outside").expect("write");
        let canonical = fs::canonicalize(temp.path().join("a/b")).expect("canonical");
        let canonical = canonical.to_str().expect("utf8").to_owned();
        assert!(open_canonical_root(&canonical).is_ok());
        fs::rename(temp.path().join("a"), temp.path().join("a-moved")).expect("rename");
        symlink(outside.path(), temp.path().join("a")).expect("symlink");
        let refused = open_canonical_root(&canonical).expect_err("swapped ancestor must be refused");
        assert_eq!(
            refused,
            CoverageGap::RootUnavailable {
                code: Errno::LOOP.raw_os_error()
            }
        );
        let followed = rustix::fs::open(
            canonical.as_str(),
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
            Mode::empty(),
        );
        assert!(
            followed.is_ok(),
            "the previous O_NOFOLLOW open would have followed the swapped ancestor"
        );
    }

    #[test]
    fn containment_requires_the_kernel_to_refuse_an_escape() {
        assert!(containment_from_escape_attempt(Err(Errno::from_raw_os_error(
            DARWIN_ENOTCAPABLE
        ))));
        assert!(!containment_from_escape_attempt(Err(Errno::INVAL)));
        assert!(!containment_from_escape_attempt(Err(Errno::ACCESS)));
        let temp = tempfile::tempdir().expect("temp");
        let opened =
            rustix::fs::open(temp.path(), OFlags::RDONLY | OFlags::DIRECTORY, Mode::empty()).expect("open");
        assert!(!containment_from_escape_attempt(Ok(opened)));
        assert_eq!(
            containment_capability().status,
            custos_core::CapabilityStatus::Available
        );
        assert!(prepare_root(temp.path().to_str().expect("utf8")).is_ok());
    }

    #[test]
    fn clones_compression_and_empty_files_are_accounted_per_file() {
        let temp = tempfile::tempdir().expect("temp");
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let noise: Vec<u8> = (0..1024 * 1024)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state.to_le_bytes()[0]
            })
            .collect();
        fs::write(temp.path().join("original.bin"), &noise).expect("original");
        let cloned = std::process::Command::new("/bin/cp")
            .arg("-c")
            .arg(temp.path().join("original.bin"))
            .arg(temp.path().join("clone.bin"))
            .status()
            .expect("cp");
        assert!(cloned.success());
        fs::write(temp.path().join("plain.txt"), vec![b'a'; 2 * 1024 * 1024]).expect("plain");
        let compressed = std::process::Command::new("/usr/bin/ditto")
            .arg("--noclone")
            .arg("--hfsCompression")
            .arg(temp.path().join("plain.txt"))
            .arg(temp.path().join("compressed.txt"))
            .status()
            .expect("ditto");
        assert!(compressed.success());
        fs::write(temp.path().join("empty"), b"").expect("empty");
        {
            use std::io::Write;
            let mut unshared = fs::File::create_new(temp.path().join("unshared.bin")).expect("unshared");
            unshared.write_all(&noise[..256 * 1024]).expect("write");
            unshared.sync_all().expect("sync");
        }
        let root = prepare_root(temp.path().to_str().expect("utf8")).expect("root");
        let page = list(&root.handle, &root.job, &CancelToken::new());
        let entry = |name: &str| {
            page.entries
                .iter()
                .find(|entry| entry.name == name)
                .expect(name)
                .clone()
        };
        let original = entry("original.bin");
        let clone = entry("clone.bin");
        for shared in [&original, &clone] {
            assert_eq!(shared.sharing.may_share_blocks, Some(true), "{shared:?}");
            let private = shared.sharing.private_bytes.expect("private size");
            assert!(private < shared.allocated_bytes.expect("allocated"), "{shared:?}");
        }
        let unshared = entry("unshared.bin");
        assert_eq!(unshared.sharing.may_share_blocks, Some(false), "{unshared:?}");
        assert_eq!(
            unshared.sharing.private_bytes, unshared.allocated_bytes,
            "{unshared:?}"
        );
        let squeezed = entry("compressed.txt");
        assert_eq!(squeezed.logical_bytes, 2 * 1024 * 1024);
        assert!(
            squeezed.allocated_bytes.expect("allocated") < squeezed.logical_bytes,
            "{squeezed:?}"
        );
        assert_eq!(
            entry("empty").sharing,
            custos_core::BlockSharing::none_allocated()
        );
    }

    #[test]
    fn regular_file_root_is_not_a_directory() {
        let temp = tempfile::tempdir().expect("temp");
        let file = temp.path().join("file");
        fs::write(&file, b"x").expect("write");
        let error = prepare_root(file.to_str().expect("utf8")).expect_err("not a directory");
        assert_eq!(error, CoverageGap::NotDirectory);
    }
}
