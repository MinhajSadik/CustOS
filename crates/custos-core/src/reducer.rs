use std::collections::HashMap;

use crate::contract::RULE_VERSION;
use crate::coverage::ProcessObservation;
use crate::finding::{Finding, FindingKind, LifecycleState, PlannedAction, Reason};
use crate::model::{CatalogEntry, EntryKind};
use crate::rules::{ApplicationCacheRule, NameRule, PlaceRule, ProtectedPlace, ScratchpadRule};
use crate::text::proper_ancestors;

#[derive(Debug, Clone)]
pub struct FindingReducer {
    root_path: String,
    findings: HashMap<String, Finding>,
    owners: HashMap<String, FindingKind>,
}

impl FindingReducer {
    pub fn new(root_path: &str) -> Self {
        Self {
            root_path: root_path.to_owned(),
            findings: HashMap::new(),
            owners: HashMap::new(),
        }
    }

    pub fn observe(&mut self, entry: &CatalogEntry) {
        if let Some((prefix, kind)) = self.owner_of(&entry.relative_path) {
            let breaks_out = !kind.is_protected_owner() && self.is_protected_leaf(entry);
            if !breaks_out {
                let prefix = prefix.to_owned();
                self.absorb(entry, &prefix);
                return;
            }
        }
        let Some(created) = self.make_finding(entry) else {
            return;
        };
        if entry.kind == EntryKind::Directory {
            self.owners.insert(entry.relative_path.clone(), created.kind);
        }
        self.findings.insert(entry.relative_path.clone(), created);
    }

    pub fn snapshot(&self) -> Vec<Finding> {
        let mut findings: Vec<Finding> = self.findings.values().cloned().collect();
        sort_findings(&mut findings);
        findings
    }

    pub fn into_findings(self) -> Vec<Finding> {
        let mut findings: Vec<Finding> = self.findings.into_values().collect();
        sort_findings(&mut findings);
        findings
    }

    fn owner_of<'a>(&'a self, path: &'a str) -> Option<(&'a str, FindingKind)> {
        if self.owners.is_empty() {
            return None;
        }
        if !path.is_empty()
            && let Some(kind) = self.owners.get(path)
        {
            return Some((path, *kind));
        }
        proper_ancestors(path).find_map(|prefix| self.owners.get(prefix).map(|kind| (prefix, *kind)))
    }

    fn make_finding(&self, entry: &CatalogEntry) -> Option<Finding> {
        let is_directory = entry.kind == EntryKind::Directory;
        let (kind, state, reason) = match NameRule::protected_directory(&entry.name) {
            Some(protected) if is_directory => {
                (protected, LifecycleState::Retained, directory_reason(protected))
            }
            _ if NameRule::is_credential(&entry.name) => (
                FindingKind::CredentialFile,
                LifecycleState::Retained,
                Reason::new(
                    "protected.credential-name",
                    "The name matches a credential or environment file. Contents were not read. The item stays protected.",
                ),
            ),
            _ if entry.kind == EntryKind::Regular && NameRule::is_database(&entry.name) => (
                FindingKind::DatabaseFile,
                LifecycleState::Retained,
                Reason::new(
                    "protected.database-name",
                    "The name matches a database file. Contents were not read. The item stays protected.",
                ),
            ),
            _ if let Some(place) = self.place_of(entry) => {
                (place.kind(), LifecycleState::Retained, place_reason(place))
            }
            _ if is_directory && NameRule::review_directory(&entry.name).is_some() => (
                FindingKind::PackageOrBuildDirectory,
                LifecycleState::ReviewRequired,
                Reason::new(
                    "review.package-or-build-directory",
                    "The directory name is a common package or build cache. That does not prove the contents are disposable, so Custos will not remove them.",
                ),
            ),
            _ if ApplicationCacheRule::matches(&entry.relative_path, &self.root_path, is_directory) => (
                FindingKind::ApplicationCacheDirectory,
                LifecycleState::ReviewRequired,
                Reason::new(
                    "review.application-cache-directory",
                    "This directory sits directly under Library/Caches, the usual macOS application-cache location. That layout does not name a disposable subset or a recovery path, so Custos will not remove it.",
                ),
            ),
            _ if ScratchpadRule::matches(
                &entry.relative_path,
                &self.root_path,
                &entry.name,
                is_directory,
            ) =>
            {
                (
                    FindingKind::ClaudeScratchpad,
                    LifecycleState::Retained,
                    Reason::new(
                        "protected.claude-scratchpad",
                        "The path matches Claude Code's documented session scratchpad. Scratchpads can hold drafts and are retained with the session. They are not disposable.",
                    ),
                )
            }
            _ => return None,
        };
        if !is_directory && kind.requires_directory() {
            return None;
        }
        Some(new_finding(entry, kind, state, reason))
    }

    fn place_of(&self, entry: &CatalogEntry) -> Option<ProtectedPlace> {
        PlaceRule::classify(
            &entry.relative_path,
            &self.root_path,
            &entry.name,
            entry.kind == EntryKind::Directory,
            entry.kind == EntryKind::Regular,
        )
    }

    fn is_protected_leaf(&self, entry: &CatalogEntry) -> bool {
        NameRule::protected_directory(&entry.name).is_some()
            || NameRule::is_credential(&entry.name)
            || (entry.kind == EntryKind::Regular && NameRule::is_database(&entry.name))
            || self.place_of(entry).is_some()
    }

    fn absorb(&mut self, entry: &CatalogEntry, prefix: &str) {
        let Some(finding) = self.findings.get_mut(prefix) else {
            return;
        };
        finding.item_count += 1;
        if entry.kind == EntryKind::Regular {
            finding.named_logical_bytes = finding.named_logical_bytes.saturating_add(entry.logical_bytes);
            match entry.allocated_bytes {
                Some(allocated) => {
                    finding.named_allocated_bytes = finding.named_allocated_bytes.saturating_add(allocated);
                }
                None => finding.allocation_complete = false,
            }
            if entry.link_count > 1 {
                finding.shared_link = true;
            }
        }
    }
}

pub fn sort_findings(findings: &mut [Finding]) {
    findings.sort_by(|left, right| {
        left.relative_path
            .cmp(&right.relative_path)
            .then_with(|| left.kind.as_str().cmp(right.kind.as_str()))
    });
}

fn place_reason(place: ProtectedPlace) -> Reason {
    match place {
        ProtectedPlace::GitLinkFile => Reason::new(
            "protected.git-worktree",
            "A .git file marks a linked Git worktree or a submodule checkout. This marker stays protected. Other items in that folder get their own findings, and none can be cleaned up in this build. Contents were not read.",
        ),
        ProtectedPlace::TimeMachineStore => Reason::new(
            "protected.backup.time-machine",
            "This is a Time Machine backup store. Backups stay protected. Manage them with Time Machine.",
        ),
        ProtectedPlace::TimeMachineBackup => Reason::new(
            "protected.backup.time-machine",
            "The name matches a Time Machine backup. Backups stay protected. Manage them with Time Machine.",
        ),
        ProtectedPlace::BackupCopy => Reason::new(
            "protected.backup.copy",
            "The name ends in .bak, which usually marks a backup copy. It may be the only copy of earlier data, so it stays protected. Contents were not read.",
        ),
        ProtectedPlace::FileProviderStorage => Reason::new(
            "protected.sync-root.file-provider",
            "macOS keeps cloud storage folders here, such as Dropbox and OneDrive. Files can be online-only placeholders or hold changes that have not uploaded yet, so this folder stays protected.",
        ),
        ProtectedPlace::ICloudContainers => Reason::new(
            "protected.sync-root.icloud",
            "This folder holds iCloud Drive and apps' iCloud documents. Files can be online-only placeholders or hold changes that have not uploaded yet, so this folder stays protected.",
        ),
        ProtectedPlace::DropboxRecord => Reason::new(
            "protected.sync-root.dropbox",
            "Dropbox keeps records about a Dropbox folder or shared folder here, so the folder that holds it is probably synced by Dropbox. Dropbox advises against deleting these records, and they stay protected. Other items in that folder get their own findings, and none can be cleaned up in this build.",
        ),
        ProtectedPlace::DropboxCache => Reason::new(
            "protected.sync-root.dropbox",
            "This is Dropbox's cache for the folder that holds it, which is synced by Dropbox. Dropbox manages and clears this cache itself. It stays protected.",
        ),
        ProtectedPlace::OneDriveCache => Reason::new(
            "protected.sync-root.onedrive",
            "OneDrive keeps its sync cache here when it is set up on this volume. Microsoft says not to change this folder. It stays protected.",
        ),
    }
}

fn directory_reason(kind: FindingKind) -> Reason {
    match kind {
        FindingKind::SourceControlDirectory => Reason::new(
            "protected.source-control",
            "Source-control metadata stays in place. A clean or merged checkout is not evidence that the directory is disposable.",
        ),
        FindingKind::ClaudeDirectory => Reason::new(
            "protected.claude-state",
            "This is Claude configuration or local state. Transcripts, memory, checkpoints, and settings stay protected. Contents were not read.",
        ),
        FindingKind::CodexDirectory => Reason::new(
            "protected.codex-state",
            "This is Codex configuration or local state. History and credentials stay protected. Contents were not read.",
        ),
        FindingKind::CopilotDirectory => Reason::new(
            "protected.copilot-state",
            "This is GitHub Copilot CLI configuration or local state. Session history, settings, and credentials stay protected. Contents were not read.",
        ),
        _ => Reason::new("protected.directory", "This directory stays protected."),
    }
}

fn new_finding(entry: &CatalogEntry, kind: FindingKind, state: LifecycleState, reason: Reason) -> Finding {
    let regular = entry.kind == EntryKind::Regular;
    Finding {
        id: format!(
            "{}|{}|{}|{}",
            kind.as_str(),
            entry.identity.device,
            entry.identity.inode,
            entry.relative_path
        ),
        relative_path: entry.relative_path.clone(),
        kind,
        state,
        reasons: vec![reason],
        item_count: 1,
        named_logical_bytes: if regular { entry.logical_bytes } else { 0 },
        named_allocated_bytes: if regular {
            entry.allocated_bytes.unwrap_or(0)
        } else {
            0
        },
        allocation_complete: !regular || entry.allocated_bytes.is_some(),
        shared_link: regular && entry.link_count > 1,
        action: PlannedAction::mutation_not_qualified(),
        identity: entry.identity,
        rule_version: RULE_VERSION.to_owned(),
    }
}

pub const ACTIVITY_OBSERVED_CODE: &str = "activity.process-name-observed";

pub fn apply_activity(findings: &mut [Finding], processes: &ProcessObservation) {
    for finding in findings.iter_mut() {
        let claude = finding.kind.is_claude() && processes.claude_name_observed;
        let codex = finding.kind.is_codex() && processes.codex_name_observed;
        let copilot = finding.kind.is_copilot() && processes.copilot_name_observed;
        if claude || codex || copilot {
            finding.state = LifecycleState::ActiveHold;
            finding.reasons.push(Reason::new(
                ACTIVITY_OBSERVED_CODE,
                "A process with this agent's executable name was visible. The session that owns any particular file was not established, so the file stays protected.",
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FileIdentity;

    fn entry(path: &str, kind: EntryKind, inode: u64) -> CatalogEntry {
        CatalogEntry {
            sharing: crate::model::BlockSharing::default(),
            relative_path: path.to_owned(),
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            identity: FileIdentity { device: 1, inode },
            kind,
            logical_bytes: if kind == EntryKind::Regular { 10 } else { 0 },
            allocated_bytes: if kind == EntryKind::Regular {
                Some(4096)
            } else {
                None
            },
            link_count: 1,
            modified_at: None,
            changed_at: None,
            depth: path.matches('/').count() as u32 + 1,
        }
    }

    #[test]
    fn protected_leaves_break_out_of_review_directories_only() {
        let mut reducer = FindingReducer::new("/root");
        reducer.observe(&entry("node_modules", EntryKind::Directory, 1));
        reducer.observe(&entry("node_modules/pkg", EntryKind::Directory, 2));
        reducer.observe(&entry("node_modules/pkg/index.js", EntryKind::Regular, 3));
        reducer.observe(&entry("node_modules/.env", EntryKind::Regular, 4));
        reducer.observe(&entry(".git", EntryKind::Directory, 5));
        reducer.observe(&entry(".git/config.db", EntryKind::Regular, 6));
        let findings = reducer.snapshot();
        let paths: Vec<&str> = findings
            .iter()
            .map(|finding| finding.relative_path.as_str())
            .collect();
        assert_eq!(paths, vec![".git", "node_modules", "node_modules/.env"]);
        let cache = &findings[1];
        assert_eq!(cache.item_count, 3);
        assert_eq!(cache.named_logical_bytes, 10);
        assert_eq!(cache.state, LifecycleState::ReviewRequired);
        assert_eq!(findings[0].item_count, 2);
        assert!(findings.iter().all(|finding| !finding.action.is_executable()));
    }

    #[test]
    fn directory_only_kinds_ignore_regular_files() {
        let mut reducer = FindingReducer::new("/root");
        reducer.observe(&entry("node_modules", EntryKind::Regular, 2));
        reducer.observe(&entry("CloudStorage", EntryKind::Regular, 3));
        reducer.observe(&entry("2011-07-03-123456.backup", EntryKind::Regular, 4));
        assert!(reducer.snapshot().is_empty());
    }

    #[test]
    fn worktrees_backups_and_sync_roots_are_protected_with_a_reason() {
        let mut reducer = FindingReducer::new("/Users/someone");
        reducer.observe(&entry("work/feature", EntryKind::Directory, 1));
        reducer.observe(&entry("work/feature/.git", EntryKind::Regular, 2));
        reducer.observe(&entry("work/feature/src.rs", EntryKind::Regular, 3));
        reducer.observe(&entry("notes.txt.bak", EntryKind::Regular, 4));
        reducer.observe(&entry("Library", EntryKind::Directory, 5));
        reducer.observe(&entry("Library/CloudStorage", EntryKind::Directory, 6));
        reducer.observe(&entry("Library/CloudStorage/Dropbox", EntryKind::Directory, 7));
        reducer.observe(&entry(
            "Library/CloudStorage/Dropbox/node_modules",
            EntryKind::Directory,
            8,
        ));
        reducer.observe(&entry(
            "Library/CloudStorage/Dropbox/a.bak",
            EntryKind::Regular,
            9,
        ));
        reducer.observe(&entry("Library/Mobile Documents", EntryKind::Directory, 10));
        reducer.observe(&entry("Old/.dropbox.cache", EntryKind::Directory, 11));
        reducer.observe(&entry("Old/.dropbox", EntryKind::Regular, 12));
        reducer.observe(&entry("node_modules", EntryKind::Directory, 13));
        reducer.observe(&entry("node_modules/dep/.git", EntryKind::Regular, 14));
        reducer.observe(&entry("node_modules/dep/index.js.bak", EntryKind::Regular, 15));
        let findings = reducer.snapshot();
        let summary: Vec<(&str, FindingKind, &str)> = findings
            .iter()
            .map(|finding| {
                (
                    finding.relative_path.as_str(),
                    finding.kind,
                    finding.reasons[0].code.as_str(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (
                    "Library/CloudStorage",
                    FindingKind::SyncRoot,
                    "protected.sync-root.file-provider"
                ),
                (
                    "Library/Mobile Documents",
                    FindingKind::SyncRoot,
                    "protected.sync-root.icloud"
                ),
                (
                    "Old/.dropbox",
                    FindingKind::SyncRoot,
                    "protected.sync-root.dropbox"
                ),
                (
                    "Old/.dropbox.cache",
                    FindingKind::SyncRoot,
                    "protected.sync-root.dropbox"
                ),
                (
                    "node_modules",
                    FindingKind::PackageOrBuildDirectory,
                    "review.package-or-build-directory"
                ),
                (
                    "node_modules/dep/.git",
                    FindingKind::SourceControlLink,
                    "protected.git-worktree"
                ),
                (
                    "node_modules/dep/index.js.bak",
                    FindingKind::Backup,
                    "protected.backup.copy"
                ),
                ("notes.txt.bak", FindingKind::Backup, "protected.backup.copy"),
                (
                    "work/feature/.git",
                    FindingKind::SourceControlLink,
                    "protected.git-worktree"
                ),
            ]
        );
        assert_eq!(findings[0].item_count, 4);
        for finding in &findings {
            assert!(!finding.action.is_executable(), "{finding:?}");
            if finding.kind != FindingKind::PackageOrBuildDirectory {
                assert_eq!(finding.state, LifecycleState::Retained, "{finding:?}");
            }
        }
    }

    #[test]
    fn library_caches_children_are_review_only_application_caches() {
        let mut reducer = FindingReducer::new("/Users/someone");
        reducer.observe(&entry("Library", EntryKind::Directory, 1));
        reducer.observe(&entry("Library/Caches", EntryKind::Directory, 2));
        reducer.observe(&entry("Library/Caches/com.example.app", EntryKind::Directory, 3));
        reducer.observe(&entry(
            "Library/Caches/com.example.app/blob",
            EntryKind::Regular,
            4,
        ));
        reducer.observe(&entry("Library/Caches/com.example.app/.env", EntryKind::Regular, 5));
        reducer.observe(&entry("Library/Caches/go-build", EntryKind::Directory, 6));
        reducer.observe(&entry("Projects/Caches/com.other.app", EntryKind::Directory, 7));
        let findings = reducer.snapshot();
        let summary: Vec<(&str, FindingKind, LifecycleState, &str)> = findings
            .iter()
            .map(|finding| {
                (
                    finding.relative_path.as_str(),
                    finding.kind,
                    finding.state,
                    finding.reasons[0].code.as_str(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                (
                    "Library/Caches/com.example.app",
                    FindingKind::ApplicationCacheDirectory,
                    LifecycleState::ReviewRequired,
                    "review.application-cache-directory"
                ),
                (
                    "Library/Caches/com.example.app/.env",
                    FindingKind::CredentialFile,
                    LifecycleState::Retained,
                    "protected.credential-name"
                ),
                (
                    "Library/Caches/go-build",
                    FindingKind::PackageOrBuildDirectory,
                    LifecycleState::ReviewRequired,
                    "review.package-or-build-directory"
                ),
            ]
        );
        let app = findings
            .iter()
            .find(|finding| finding.relative_path == "Library/Caches/com.example.app")
            .expect("app cache");
        assert_eq!(app.item_count, 2);
        assert_eq!(app.named_logical_bytes, 10);
        assert!(!app.action.is_executable());
    }

    #[test]
    fn nested_owner_uses_longest_prefix() {
        let mut reducer = FindingReducer::new("/root");
        reducer.observe(&entry("a/.claude", EntryKind::Directory, 1));
        reducer.observe(&entry("a/.claude/x/node_modules", EntryKind::Directory, 2));
        reducer.observe(&entry("a/.claude/x/node_modules/f", EntryKind::Regular, 3));
        let findings = reducer.snapshot();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].item_count, 3);
    }

    #[test]
    fn observed_process_names_hold_matching_agent_findings() {
        let mut reducer = FindingReducer::new("/root");
        reducer.observe(&entry(".claude", EntryKind::Directory, 1));
        reducer.observe(&entry(".codex", EntryKind::Directory, 2));
        reducer.observe(&entry(".git", EntryKind::Directory, 3));
        let mut findings = reducer.snapshot();
        apply_activity(
            &mut findings,
            &ProcessObservation {
                claude_name_observed: true,
                codex_name_observed: false,
                copilot_name_observed: false,
                go_name_observed: false,
                failed: false,
            },
        );
        let states: Vec<LifecycleState> = findings.iter().map(|finding| finding.state).collect();
        assert_eq!(
            states,
            vec![
                LifecycleState::ActiveHold,
                LifecycleState::Retained,
                LifecycleState::Retained
            ]
        );
        assert!(
            findings[0]
                .reasons
                .iter()
                .any(|reason| reason.code == ACTIVITY_OBSERVED_CODE)
        );
    }
}
