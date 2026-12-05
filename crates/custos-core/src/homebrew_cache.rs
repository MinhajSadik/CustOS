use std::collections::{HashMap, HashSet};

use crate::contract::RULE_VERSION;
use crate::finding::{Finding, FindingKind, LifecycleState, PlannedAction, Reason};
use crate::model::{CatalogEntry, EntryKind};
use crate::text::fold;

pub const PRUNE_AGE_SECONDS: i64 = 120 * 24 * 60 * 60;

pub const PRODUCER_VERSION: &str = "homebrew-7.0.16";

pub const EXCLUDED_LAYOUT: &str = "excluded.homebrew-cache.unverified-layout";
pub const EXCLUDED_KIND: &str = "excluded.homebrew-cache.not-file-or-symlink";
pub const EXCLUDED_NAME: &str = "excluded.homebrew-cache.name-pattern";
pub const EXCLUDED_MARKER: &str = "excluded.homebrew-cache.marker";
pub const EXCLUDED_RECENT: &str = "excluded.homebrew-cache.recent";
pub const EXCLUDED_CLOCK: &str = "excluded.homebrew-cache.clock-moved-backwards";
pub const EXCLUDED_MTIME: &str = "excluded.homebrew-cache.mtime-unavailable";
pub const EXCLUDED_CTIME: &str = "excluded.homebrew-cache.ctime-unavailable";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PruneDecision {
    Eligible,
    Excluded(Reason),
}

impl PruneDecision {
    pub fn is_eligible(&self) -> bool {
        matches!(self, Self::Eligible)
    }

    pub fn excluded(code: &str, detail: &str) -> Self {
        Self::Excluded(Reason::new(code, detail))
    }
}

#[derive(Debug, Clone, Default)]
struct CacheRoot {
    has_downloads: bool,
    has_cask: bool,
    download_named_children: usize,
    candidates: Vec<CatalogEntry>,
}

impl CacheRoot {
    fn layout_verified(&self) -> bool {
        self.has_downloads || self.has_cask || self.download_named_children > 0
    }
}

#[derive(Debug, Default)]
pub struct HomebrewCacheReducer {
    roots: HashMap<String, CacheRoot>,
}

#[derive(Debug, Default)]
pub struct HomebrewCacheFinish {
    pub findings: Vec<Finding>,
    pub roots_with_eligible: HashSet<String>,
    pub verified_roots: HashSet<String>,
}

impl HomebrewCacheReducer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&mut self, entry: &CatalogEntry) {
        if entry.kind == EntryKind::Directory && entry.name == "Homebrew" {
            self.roots.entry(entry.relative_path.clone()).or_default();
        }
        let Some(root_path) = self.root_for(&entry.relative_path) else {
            return;
        };
        let relative = entry.relative_path.clone();
        let Some(root) = self.roots.get_mut(&root_path) else {
            return;
        };
        let suffix = if root_path.is_empty() {
            relative.as_str()
        } else if relative.len() > root_path.len() + 1 && relative.starts_with(&root_path) {
            &relative[root_path.len() + 1..]
        } else {
            return;
        };
        if suffix.is_empty() {
            return;
        }
        match suffix.split_once('/') {
            None => {
                match (entry.kind, entry.name.as_str()) {
                    (EntryKind::Directory, "downloads") => root.has_downloads = true,
                    (EntryKind::Directory, "Cask") => root.has_cask = true,
                    (EntryKind::Directory | EntryKind::Regular | EntryKind::Symlink, name)
                        if is_download_cache_name(name) =>
                    {
                        root.download_named_children += 1;
                        if entry.kind == EntryKind::Regular || entry.kind == EntryKind::Symlink {
                            root.candidates.push(entry.clone());
                        }
                    }
                    (EntryKind::Regular | EntryKind::Symlink, _) => {
                        root.candidates.push(entry.clone());
                    }
                    _ => {}
                }
            }
            Some(("Cask", rest)) if !rest.contains('/') => {
                if entry.kind == EntryKind::Regular || entry.kind == EntryKind::Symlink {
                    root.candidates.push(entry.clone());
                }
            }
            _ => {}
        }
    }

    pub fn finish(self, now_ms: i64) -> HomebrewCacheFinish {
        let now_secs = now_ms.div_euclid(1000);
        let mut findings = Vec::new();
        let mut roots_with_eligible = HashSet::new();
        let mut verified_roots = HashSet::new();
        for (root_path, root) in self.roots {
            if !root.layout_verified() {
                continue;
            }
            verified_roots.insert(root_path.clone());
            let before = findings.len();
            for entry in &root.candidates {
                let decision = evaluate_candidate(entry, true, now_secs);
                if decision.is_eligible() {
                    findings.push(eligible_finding(entry, &root_path));
                }
            }
            if findings.len() > before {
                roots_with_eligible.insert(root_path);
            }
        }
        findings.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
        HomebrewCacheFinish {
            findings,
            roots_with_eligible,
            verified_roots,
        }
    }

    fn root_for(&self, path: &str) -> Option<String> {
        if self.roots.is_empty() {
            return None;
        }
        if self.roots.contains_key(path) {
            return Some(path.to_owned());
        }
        let mut best: Option<&str> = None;
        for root in self.roots.keys() {
            let covers = if root.is_empty() {
                !path.is_empty()
            } else {
                path.len() > root.len()
                    && path.starts_with(root.as_str())
                    && path.as_bytes().get(root.len()) == Some(&b'/')
            };
            if covers && best.is_none_or(|current| root.len() > current.len()) {
                best = Some(root.as_str());
            }
        }
        best.map(str::to_owned)
    }
}

pub fn is_download_cache_name(name: &str) -> bool {
    if name.starts_with('.') {
        return false;
    }
    let Some((prefix, rest)) = name.split_once("--") else {
        return false;
    };
    !prefix.is_empty() && !rest.is_empty()
}

pub fn brew_prune_would_delete(entry: &CatalogEntry, now_secs: i64) -> bool {
    if entry.kind != EntryKind::Regular && entry.kind != EntryKind::Symlink {
        return false;
    }
    if fold(&entry.name) == ".cleaned" || entry.name == ".cleaned" {
        return false;
    }
    let Some(modified_at) = entry.modified_at else {
        return false;
    };
    let Some(changed_at) = entry.changed_at else {
        return false;
    };
    if modified_at > now_secs || changed_at > now_secs {
        return false;
    }
    now_secs.saturating_sub(modified_at) > PRUNE_AGE_SECONDS
        && now_secs.saturating_sub(changed_at) > PRUNE_AGE_SECONDS
}

pub fn evaluate_candidate(entry: &CatalogEntry, layout_verified: bool, now_secs: i64) -> PruneDecision {
    if !layout_verified {
        return PruneDecision::excluded(
            EXCLUDED_LAYOUT,
            "The Homebrew directory does not match a verified download-cache layout (downloads/, Cask/, or a -- named download). No entry is a prune candidate.",
        );
    }
    if entry.name == ".cleaned" {
        return PruneDecision::excluded(
            EXCLUDED_MARKER,
            "The .cleaned marker is outside Homebrew's age-prune set. brew cleanup keeps touching it after a clean.",
        );
    }
    if entry.kind != EntryKind::Regular && entry.kind != EntryKind::Symlink {
        return PruneDecision::excluded(
            EXCLUDED_KIND,
            "Homebrew's default age prune removes aged files and symlinks. Directories stay out of this class unless a later contract covers them.",
        );
    }
    if !is_download_cache_name(&entry.name) {
        return PruneDecision::excluded(
            EXCLUDED_NAME,
            "The name is not a Homebrew download cache entry (prefix--version). Bootsnap, api, and other nested caches stay out of this class.",
        );
    }
    let Some(modified_at) = entry.modified_at else {
        return PruneDecision::excluded(
            EXCLUDED_MTIME,
            "Modification time is unavailable, so Custos cannot apply Homebrew's age prune rule.",
        );
    };
    let Some(changed_at) = entry.changed_at else {
        return PruneDecision::excluded(
            EXCLUDED_CTIME,
            "Change time is unavailable, so Custos cannot apply Homebrew's age prune rule, which requires both mtime and ctime.",
        );
    };
    if modified_at > now_secs || changed_at > now_secs {
        return PruneDecision::excluded(
            EXCLUDED_CLOCK,
            "A timestamp is in the future relative to the scan clock, so the entry is not eligible.",
        );
    }
    if now_secs.saturating_sub(modified_at) <= PRUNE_AGE_SECONDS
        || now_secs.saturating_sub(changed_at) <= PRUNE_AGE_SECONDS
    {
        return PruneDecision::excluded(
            EXCLUDED_RECENT,
            "The entry is not older than 120 days on both mtime and ctime, so brew cleanup's default age prune would keep it.",
        );
    }
    PruneDecision::Eligible
}

fn eligible_finding(entry: &CatalogEntry, root_path: &str) -> Finding {
    let root_label = if root_path.is_empty() {
        "Homebrew"
    } else {
        root_path
    };
    Finding {
        id: format!(
            "{}|{}|{}|{}",
            FindingKind::HomebrewCachePruneEntry.as_str(),
            entry.identity.device,
            entry.identity.inode,
            entry.relative_path
        ),
        relative_path: entry.relative_path.clone(),
        kind: FindingKind::HomebrewCachePruneEntry,
        state: LifecycleState::VerifiedDisposable,
        reasons: vec![Reason::new(
            "eligible.homebrew.cache.prune",
            &format!(
                "This file matches Homebrew {PRODUCER_VERSION}'s default age-prune set inside the verified cache at {root_label}: a download-named file or symlink under the cache root or Cask/, with both mtime and ctime older than 120 days (HOMEBREW_CLEANUP_MAX_AGE_DAYS)."
            ),
        )],
        item_count: 1,
        named_logical_bytes: entry.logical_bytes,
        named_allocated_bytes: entry.allocated_bytes.unwrap_or(0),
        allocation_complete: entry.allocated_bytes.is_some(),
        shared_link: entry.link_count > 1,
        action: PlannedAction::move_to_custody(),
        identity: entry.identity,
        rule_version: RULE_VERSION.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FileIdentity;

    fn entry(
        path: &str,
        kind: EntryKind,
        inode: u64,
        modified_at: Option<i64>,
        changed_at: Option<i64>,
    ) -> CatalogEntry {
        let name = path.rsplit('/').next().unwrap_or(path).to_owned();
        CatalogEntry {
            relative_path: path.to_owned(),
            name,
            identity: FileIdentity { device: 1, inode },
            kind,
            logical_bytes: 10,
            allocated_bytes: Some(10),
            link_count: 1,
            modified_at,
            changed_at,
            depth: path.matches('/').count() as u32 + 1,
            sharing: Default::default(),
        }
    }

    fn verified_cache(now_secs: i64) -> HomebrewCacheReducer {
        let mut reducer = HomebrewCacheReducer::new();
        reducer.observe(&entry("Library/Caches/Homebrew", EntryKind::Directory, 1, Some(now_secs), Some(now_secs)));
        reducer.observe(&entry(
            "Library/Caches/Homebrew/downloads",
            EntryKind::Directory,
            2,
            Some(now_secs),
            Some(now_secs),
        ));
        reducer
    }

    #[test]
    fn download_names_require_double_dash_suffix() {
        assert!(is_download_cache_name("wget--1.21.4"));
        assert!(is_download_cache_name("foo_bottle_manifest--1.0"));
        assert!(!is_download_cache_name("wget"));
        assert!(!is_download_cache_name("--1.0"));
        assert!(!is_download_cache_name(".hidden--1.0"));
        assert!(!is_download_cache_name("wget--"));
    }

    #[test]
    fn prune_requires_both_timestamps_older_than_120_days() {
        let now = 1_700_000_000i64;
        let old = now - PRUNE_AGE_SECONDS - 1;
        let recent = now - 60;
        let aged = entry(
            "Library/Caches/Homebrew/wget--1.21.4",
            EntryKind::Regular,
            3,
            Some(old),
            Some(old),
        );
        let mtime_only = entry(
            "Library/Caches/Homebrew/curl--8.0.0",
            EntryKind::Regular,
            4,
            Some(old),
            Some(recent),
        );
        assert!(brew_prune_would_delete(&aged, now));
        assert!(!brew_prune_would_delete(&mtime_only, now));
        assert!(evaluate_candidate(&aged, true, now).is_eligible());
        assert!(!evaluate_candidate(&mtime_only, true, now).is_eligible());
    }

    #[test]
    fn eligible_set_matches_brew_prune_on_the_same_fixture() {
        let now = 1_700_000_000i64;
        let old = now - PRUNE_AGE_SECONDS - 10;
        let recent = now - 3_600;
        let mut reducer = verified_cache(now);
        let items = [
            entry(
                "Library/Caches/Homebrew/wget--1.21.4",
                EntryKind::Regular,
                10,
                Some(old),
                Some(old),
            ),
            entry(
                "Library/Caches/Homebrew/curl--8.0.0",
                EntryKind::Symlink,
                11,
                Some(recent),
                Some(recent),
            ),
            entry(
                "Library/Caches/Homebrew/Cask/app--1.0.dmg",
                EntryKind::Regular,
                12,
                Some(old),
                Some(old),
            ),
            entry(
                "Library/Caches/Homebrew/.cleaned",
                EntryKind::Regular,
                13,
                Some(old),
                Some(old),
            ),
            entry(
                "Library/Caches/Homebrew/linkage.db",
                EntryKind::Regular,
                14,
                Some(old),
                Some(old),
            ),
        ];
        for item in &items {
            reducer.observe(item);
        }
        let finished = reducer.finish(now * 1000);
        let eligible: HashSet<_> = finished
            .findings
            .iter()
            .map(|finding| finding.relative_path.as_str())
            .collect();
        let expected: HashSet<_> = items
            .iter()
            .filter(|item| {
                is_download_cache_name(&item.name)
                    && (item.kind == EntryKind::Regular || item.kind == EntryKind::Symlink)
                    && brew_prune_would_delete(item, now)
            })
            .map(|item| item.relative_path.as_str())
            .collect();
        assert_eq!(eligible, expected);
        assert!(eligible.contains("Library/Caches/Homebrew/wget--1.21.4"));
        assert!(eligible.contains("Library/Caches/Homebrew/Cask/app--1.0.dmg"));
        assert!(!eligible.contains("Library/Caches/Homebrew/curl--8.0.0"));
        assert!(!eligible.contains("Library/Caches/Homebrew/.cleaned"));
        assert!(!eligible.contains("Library/Caches/Homebrew/linkage.db"));
        assert!(finished.findings.iter().all(|finding| {
            finding.state == LifecycleState::VerifiedDisposable && finding.action.is_executable()
        }));
    }

    #[test]
    fn unverified_homebrew_directory_yields_no_candidates() {
        let now = 1_700_000_000i64;
        let old = now - PRUNE_AGE_SECONDS - 1;
        let mut reducer = HomebrewCacheReducer::new();
        reducer.observe(&entry("Library/Caches/Homebrew", EntryKind::Directory, 1, Some(now), Some(now)));
        reducer.observe(&entry(
            "Library/Caches/Homebrew/bootsnap",
            EntryKind::Directory,
            2,
            Some(now),
            Some(now),
        ));
        reducer.observe(&entry(
            "Library/Caches/Homebrew/linkage.db",
            EntryKind::Regular,
            3,
            Some(old),
            Some(old),
        ));
        let finished = reducer.finish(now * 1000);
        assert!(finished.findings.is_empty());
        assert!(finished.verified_roots.is_empty());
    }

    #[test]
    fn root_named_homebrew_is_supported() {
        let now = 1_700_000_000i64;
        let old = now - PRUNE_AGE_SECONDS - 1;
        let mut reducer = HomebrewCacheReducer::new();
        reducer.observe(&CatalogEntry {
            relative_path: String::new(),
            name: "Homebrew".to_owned(),
            identity: FileIdentity { device: 1, inode: 1 },
            kind: EntryKind::Directory,
            logical_bytes: 0,
            allocated_bytes: None,
            link_count: 1,
            modified_at: Some(now),
            changed_at: Some(now),
            depth: 0,
            sharing: Default::default(),
        });
        reducer.observe(&entry("downloads", EntryKind::Directory, 2, Some(now), Some(now)));
        reducer.observe(&entry("wget--1.21.4", EntryKind::Regular, 3, Some(old), Some(old)));
        let finished = reducer.finish(now * 1000);
        assert_eq!(finished.findings.len(), 1);
        assert_eq!(finished.findings[0].relative_path, "wget--1.21.4");
        assert!(finished.roots_with_eligible.contains(""));
    }
}
