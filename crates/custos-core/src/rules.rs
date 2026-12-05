use crate::finding::FindingKind;
use crate::text::fold;

#[derive(Debug, Clone, Copy)]
pub struct NameRule;

impl NameRule {
    pub fn is_credential(name: &str) -> bool {
        let folded = fold(name);
        let folded = folded.as_ref();
        if folded == ".env" || folded.starts_with(".env.") {
            return true;
        }
        matches!(
            folded,
            "credentials" | "credentials.json" | "id_rsa" | "id_ed25519" | "secrets.json"
        ) || folded.ends_with(".pem")
            || folded.ends_with(".p12")
    }

    pub fn is_database(name: &str) -> bool {
        let folded = fold(name);
        [".sqlite", ".sqlite3", ".sqlite-wal", ".sqlite-shm", ".db"]
            .iter()
            .any(|suffix| folded.ends_with(suffix))
    }

    pub fn protected_directory(name: &str) -> Option<FindingKind> {
        match fold(name).as_ref() {
            ".git" | ".svn" | ".hg" => Some(FindingKind::SourceControlDirectory),
            ".claude" => Some(FindingKind::ClaudeDirectory),
            ".codex" => Some(FindingKind::CodexDirectory),
            ".copilot" => Some(FindingKind::CopilotDirectory),
            _ => None,
        }
    }

    pub fn review_directory(name: &str) -> Option<FindingKind> {
        match fold(name).as_ref() {
            "node_modules"
            | "__pycache__"
            | ".build"
            | "deriveddata"
            | ".next"
            | "go-build"
            | ".turbo"
            | ".parcel-cache"
            | ".angular"
            | ".nuxt"
            | ".output"
            | ".svelte-kit"
            | ".pytest_cache"
            | ".venv"
            | "venv" => Some(FindingKind::PackageOrBuildDirectory),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectedPlace {
    GitLinkFile,
    TimeMachineStore,
    TimeMachineBackup,
    BackupCopy,
    FileProviderStorage,
    ICloudContainers,
    DropboxRecord,
    DropboxCache,
    OneDriveCache,
}

impl ProtectedPlace {
    pub fn kind(self) -> FindingKind {
        match self {
            Self::GitLinkFile => FindingKind::SourceControlLink,
            Self::TimeMachineStore | Self::TimeMachineBackup | Self::BackupCopy => FindingKind::Backup,
            Self::FileProviderStorage
            | Self::ICloudContainers
            | Self::DropboxRecord
            | Self::DropboxCache
            | Self::OneDriveCache => FindingKind::SyncRoot,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlaceRule;

impl PlaceRule {
    pub fn classify(
        relative_path: &str,
        root_path: &str,
        name: &str,
        is_directory: bool,
        is_regular: bool,
    ) -> Option<ProtectedPlace> {
        let folded = fold(name);
        let folded = folded.as_ref();
        let under_library =
            || parent_component(relative_path, root_path).is_some_and(|parent| fold(parent) == "library");
        match folded {
            ".git" if is_regular => Some(ProtectedPlace::GitLinkFile),
            "backups.backupdb" if is_directory => Some(ProtectedPlace::TimeMachineStore),
            "cloudstorage" if is_directory && under_library() => Some(ProtectedPlace::FileProviderStorage),
            "mobile documents" if is_directory && under_library() => Some(ProtectedPlace::ICloudContainers),
            ".dropbox" if is_directory || is_regular => Some(ProtectedPlace::DropboxRecord),
            ".dropbox.cache" if is_directory => Some(ProtectedPlace::DropboxCache),
            _ if is_directory && folded.starts_with(".odcontainer") => Some(ProtectedPlace::OneDriveCache),
            _ if is_directory && is_time_machine_backup_name(folded) => {
                Some(ProtectedPlace::TimeMachineBackup)
            }
            _ if (is_directory || is_regular) && folded.len() > 4 && folded.ends_with(".bak") => {
                Some(ProtectedPlace::BackupCopy)
            }
            _ => None,
        }
    }
}

fn parent_component<'a>(relative_path: &'a str, root_path: &'a str) -> Option<&'a str> {
    if let Some((parent, _)) = relative_path.rsplit_once('/') {
        return parent.rsplit('/').next();
    }
    let root = root_path.trim_end_matches('/');
    if relative_path.is_empty() {
        let (parent, _) = root.rsplit_once('/')?;
        return parent.rsplit('/').next();
    }
    root.rsplit('/').next()
}

fn is_time_machine_backup_name(folded: &str) -> bool {
    let Some(stamp) = folded.strip_suffix(".backup") else {
        return false;
    };
    let bytes = stamp.as_bytes();
    bytes.len() == 17
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 | 10 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

#[derive(Debug, Clone, Copy)]
pub struct ScratchpadRule;

impl ScratchpadRule {
    pub fn matches(relative_path: &str, root_path: &str, name: &str, is_directory: bool) -> bool {
        if !is_directory || fold(name) != "scratchpad" {
            return false;
        }
        let combined = if relative_path.is_empty() {
            root_path.to_owned()
        } else if root_path == "/" {
            format!("/{relative_path}")
        } else {
            format!("{root_path}/{relative_path}")
        };
        let parts: Vec<&str> = combined.split('/').filter(|part| !part.is_empty()).collect();
        let Some(scratch_index) = parts.iter().rposition(|part| fold(part) == "scratchpad") else {
            return false;
        };
        if scratch_index + 1 != parts.len() {
            return false;
        }
        let Some(uid_index) = parts.iter().position(|part| is_claude_temp_component(part)) else {
            return false;
        };
        scratch_index >= uid_index + 2
    }
}

fn is_claude_temp_component(component: &str) -> bool {
    match component.strip_prefix("claude-") {
        Some(suffix) => !suffix.is_empty() && suffix.chars().all(char::is_numeric),
        None => false,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ApplicationCacheRule;

impl ApplicationCacheRule {
    pub fn matches(relative_path: &str, root_path: &str, is_directory: bool) -> bool {
        if !is_directory {
            return false;
        }
        let combined = if relative_path.is_empty() {
            root_path.to_owned()
        } else if root_path == "/" {
            format!("/{relative_path}")
        } else {
            format!("{root_path}/{relative_path}")
        };
        let parts: Vec<&str> = combined.split('/').filter(|part| !part.is_empty()).collect();
        if parts.len() < 3 {
            return false;
        }
        let n = parts.len();
        fold(parts[n - 2]).as_ref() == "caches" && fold(parts[n - 3]).as_ref() == "library"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratchpad_shape_requires_documented_ancestors() {
        assert!(ScratchpadRule::matches(
            "claude-501/project/session/scratchpad",
            "/private/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "scratchpad",
            "/private/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-501/scratchpad",
            "/private/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-501/project/session/scratchpad",
            "/private/tmp",
            "scratchpad",
            false
        ));
        assert!(ScratchpadRule::matches(
            "",
            "/private/tmp/claude-501/p/s/scratchpad",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-x/p/s/scratchpad",
            "/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-/p/s/scratchpad",
            "/tmp",
            "scratchpad",
            true
        ));
    }

    #[test]
    fn credential_and_database_names_fold_case() {
        assert!(NameRule::is_credential(".ENV"));
        assert!(NameRule::is_credential(".env.local"));
        assert!(NameRule::is_credential("Server.PEM"));
        assert!(!NameRule::is_credential("server.key"));
        assert!(!NameRule::is_credential("environment"));
        assert!(NameRule::is_database("cache.SQLite3"));
        assert!(NameRule::is_database("state.db"));
        assert!(!NameRule::is_database("db"));
        assert_eq!(
            NameRule::protected_directory(".Git"),
            Some(FindingKind::SourceControlDirectory)
        );
        assert_eq!(
            NameRule::review_directory("DerivedData"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(
            NameRule::review_directory(".Turbo"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(
            NameRule::review_directory(".parcel-cache"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(
            NameRule::review_directory(".pytest_cache"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(
            NameRule::review_directory(".venv"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(
            NameRule::review_directory("venv"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(
            NameRule::protected_directory(".Copilot"),
            Some(FindingKind::CopilotDirectory)
        );
        assert_eq!(NameRule::review_directory("dist"), None);
        assert_eq!(NameRule::review_directory("target"), None);
        assert_eq!(NameRule::review_directory("build"), None);
        assert_eq!(NameRule::review_directory("vendor"), None);
    }

    #[test]
    fn library_caches_children_are_application_cache_directories() {
        let home = "/Users/someone";
        assert!(ApplicationCacheRule::matches(
            "Library/Caches/com.example.app",
            home,
            true
        ));
        assert!(ApplicationCacheRule::matches(
            "Caches/com.example.app",
            "/Users/someone/Library",
            true
        ));
        assert!(ApplicationCacheRule::matches(
            "com.example.app",
            "/Users/someone/Library/Caches",
            true
        ));
        assert!(ApplicationCacheRule::matches(
            "",
            "/Users/someone/Library/Caches/com.example.app",
            true
        ));
        assert!(ApplicationCacheRule::matches(
            "Library/Caches/Homebrew",
            home,
            true
        ));
        assert!(!ApplicationCacheRule::matches(
            "Library/Caches",
            home,
            true
        ));
        assert!(!ApplicationCacheRule::matches(
            "Library/Caches/com.example.app/sub",
            home,
            true
        ));
        assert!(!ApplicationCacheRule::matches(
            "Caches/com.example.app",
            home,
            true
        ));
        assert!(!ApplicationCacheRule::matches(
            "Library/Caches/com.example.app",
            home,
            false
        ));
        assert!(!ApplicationCacheRule::matches(
            "Library/Application Support/com.example.app",
            home,
            true
        ));
        assert!(!ApplicationCacheRule::matches("com.example.app", home, true));
    }

    fn place(relative: &str, root: &str, directory: bool) -> Option<ProtectedPlace> {
        let name = if relative.is_empty() {
            root.rsplit('/').next().unwrap_or(root)
        } else {
            relative.rsplit('/').next().unwrap_or(relative)
        };
        PlaceRule::classify(relative, root, name, directory, !directory)
    }

    #[test]
    fn git_link_files_are_regular_files_only() {
        assert_eq!(place("wt/.git", "/r", false), Some(ProtectedPlace::GitLinkFile));
        assert_eq!(place("wt/.GIT", "/r", false), Some(ProtectedPlace::GitLinkFile));
        assert_eq!(place("wt/.git", "/r", true), None);
        assert_eq!(PlaceRule::classify(".git", "/r", ".git", false, false), None);
    }

    #[test]
    fn time_machine_layouts_follow_tmutil() {
        assert_eq!(
            place("Backups.backupdb", "/Volumes/Chronoton", true),
            Some(ProtectedPlace::TimeMachineStore)
        );
        assert_eq!(
            place("x/2011-07-03-123456.backup", "/Volumes/.timemachine", true),
            Some(ProtectedPlace::TimeMachineBackup)
        );
        assert_eq!(place("x/2011-07-03-12345.backup", "/r", true), None);
        assert_eq!(place("x/2011-07-03_123456.backup", "/r", true), None);
        assert_eq!(place("x/2011-07-03-123456.backup", "/r", false), None);
        assert_eq!(place("x/notes.backup", "/r", true), None);
    }

    #[test]
    fn backup_copies_need_a_name_before_the_suffix() {
        assert_eq!(
            place("settings.json.bak", "/r", false),
            Some(ProtectedPlace::BackupCopy)
        );
        assert_eq!(place("old.BAK", "/r", true), Some(ProtectedPlace::BackupCopy));
        assert_eq!(place(".bak", "/r", false), None);
        assert_eq!(place("bak", "/r", false), None);
        assert_eq!(place("x.bakery", "/r", false), None);
    }

    #[test]
    fn sync_containers_must_sit_directly_in_a_library_folder() {
        let home = "/Users/someone";
        assert_eq!(
            place("Library/CloudStorage", home, true),
            Some(ProtectedPlace::FileProviderStorage)
        );
        assert_eq!(
            place("CloudStorage", "/Users/someone/Library", true),
            Some(ProtectedPlace::FileProviderStorage)
        );
        assert_eq!(
            place("", "/Users/someone/Library/CloudStorage", true),
            Some(ProtectedPlace::FileProviderStorage)
        );
        assert_eq!(
            place("Library/Mobile Documents", home, true),
            Some(ProtectedPlace::ICloudContainers)
        );
        assert_eq!(place("Projects/CloudStorage", home, true), None);
        assert_eq!(place("Library/CloudStorage", home, false), None);
        assert_eq!(place("", "/CloudStorage", true), None);
        assert_eq!(place("CloudStorage", "/", true), None);
    }

    #[test]
    fn dropbox_and_onedrive_markers_follow_vendor_names() {
        assert_eq!(
            place("Dropbox/.dropbox", "/r", false),
            Some(ProtectedPlace::DropboxRecord)
        );
        assert_eq!(
            place("Shared/.dropbox", "/r", true),
            Some(ProtectedPlace::DropboxRecord)
        );
        assert_eq!(
            place("Dropbox/.dropbox.cache", "/r", true),
            Some(ProtectedPlace::DropboxCache)
        );
        assert_eq!(place("Dropbox/.dropbox.cache", "/r", false), None);
        assert_eq!(
            place(".ODContainer-OneDrive", "/Volumes/BigDrive", true),
            Some(ProtectedPlace::OneDriveCache)
        );
        assert_eq!(place(".ODContainer-OneDrive", "/Volumes/BigDrive", false), None);
        assert_eq!(
            PlaceRule::classify(".dropbox", "/r", ".dropbox", false, false),
            None
        );
    }

    #[test]
    fn every_place_maps_to_a_protected_kind() {
        for place in [
            ProtectedPlace::GitLinkFile,
            ProtectedPlace::TimeMachineStore,
            ProtectedPlace::TimeMachineBackup,
            ProtectedPlace::BackupCopy,
            ProtectedPlace::FileProviderStorage,
            ProtectedPlace::ICloudContainers,
            ProtectedPlace::DropboxRecord,
            ProtectedPlace::DropboxCache,
            ProtectedPlace::OneDriveCache,
        ] {
            assert!(place.kind().is_protected_owner(), "{place:?}");
            assert!(!place.kind().requires_directory(), "{place:?}");
        }
    }
}
