use std::collections::HashMap;

use crate::contract::RULE_VERSION;
use crate::coverage::ProcessObservation;
use crate::finding::{Finding, FindingKind, LifecycleState, PlannedAction, Reason};
use crate::model::{CatalogEntry, EntryKind};
use crate::rules::{NameRule, ScratchpadRule};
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
            let breaks_out = !kind.is_protected_owner() && is_protected_leaf(entry);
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
            _ if is_directory && NameRule::review_directory(&entry.name).is_some() => (
                FindingKind::PackageOrBuildDirectory,
                LifecycleState::ReviewRequired,
                Reason::new(
                    "review.package-or-build-directory",
                    "The directory name is a common package or build cache. That does not prove the contents are disposable, so Custos will not remove them.",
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

pub(crate) fn sort_findings(findings: &mut [Finding]) {
    findings.sort_by(|left, right| {
        left.relative_path
            .cmp(&right.relative_path)
            .then_with(|| left.kind.as_str().cmp(right.kind.as_str()))
    });
}

fn is_protected_leaf(entry: &CatalogEntry) -> bool {
    NameRule::protected_directory(&entry.name).is_some()
        || NameRule::is_credential(&entry.name)
        || (entry.kind == EntryKind::Regular && NameRule::is_database(&entry.name))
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
        if claude || codex {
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
        reducer.observe(&entry(".git", EntryKind::Regular, 1));
        reducer.observe(&entry("node_modules", EntryKind::Regular, 2));
        assert!(reducer.snapshot().is_empty());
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
