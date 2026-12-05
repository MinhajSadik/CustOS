use std::collections::{HashMap, HashSet};

use crate::contract::RULE_VERSION;
use crate::coverage::ProcessObservation;
use crate::finding::{Finding, FindingKind, LifecycleState, PlannedAction, Reason};
use crate::model::{CatalogEntry, EntryKind};
use crate::text::fold;

pub const TRIM_AGE_SECONDS: i64 = 5 * 24 * 60 * 60 + 60 * 60;

pub const PRODUCER_VERSION: &str = "go-1.27.3";

pub const EXCLUDED_NOT_REGULAR: &str = "excluded.go-cache.not-regular-file";
pub const EXCLUDED_MULTI_LINK: &str = "excluded.go-cache.multi-link";
pub const EXCLUDED_NAME: &str = "excluded.go-cache.name-pattern";
pub const EXCLUDED_PARENT: &str = "excluded.go-cache.hex-parent";
pub const EXCLUDED_LAYOUT: &str = "excluded.go-cache.unverified-layout";
pub const EXCLUDED_RECENT: &str = "excluded.go-cache.recent";
pub const EXCLUDED_CLOCK: &str = "excluded.go-cache.clock-moved-backwards";
pub const EXCLUDED_MTIME: &str = "excluded.go-cache.mtime-unavailable";
pub const EXCLUDED_GO_PROCESS: &str = "excluded.go-cache.go-process-observed";
pub const EXCLUDED_PROCESS_TABLE: &str = "excluded.go-cache.process-table-unavailable";
pub const EXCLUDED_TOP_LEVEL: &str = "excluded.go-cache.top-level-marker";
pub const EXCLUDED_FUZZ: &str = "excluded.go-cache.fuzz-directory";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrimDecision {
    Eligible,
    Excluded(Reason),
}

impl TrimDecision {
    pub fn is_eligible(&self) -> bool {
        matches!(self, Self::Eligible)
    }

    pub fn excluded(code: &str, detail: &str) -> Self {
        Self::Excluded(Reason::new(code, detail))
    }
}

#[derive(Debug, Clone, Default)]
struct CacheRoot {
    has_readme: bool,
    has_trim_txt: bool,
    hex_dirs: HashSet<String>,
    candidates: Vec<CatalogEntry>,
}

impl CacheRoot {
    fn layout_verified(&self) -> bool {
        self.has_readme && self.has_trim_txt && self.hex_dirs.len() == 256
    }
}

#[derive(Debug, Default)]
pub struct GoBuildCacheReducer {
    roots: HashMap<String, CacheRoot>,
}

#[derive(Debug, Default)]
pub struct GoCacheFinish {
    pub findings: Vec<Finding>,
    pub roots_with_eligible: HashSet<String>,
}

impl GoBuildCacheReducer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe(&mut self, entry: &CatalogEntry) {
        if entry.kind == EntryKind::Directory && fold(&entry.name) == "go-build" {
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
            None => match (entry.kind, entry.name.as_str()) {
                (EntryKind::Regular, "README") => root.has_readme = true,
                (EntryKind::Regular, "trim.txt") => root.has_trim_txt = true,
                (EntryKind::Directory, name) if is_hex_byte_dir(name) => {
                    root.hex_dirs.insert(name.to_owned());
                }
                _ => {}
            },
            Some((hex, rest)) if is_hex_byte_dir(hex) && !rest.contains('/') => {
                if is_trim_entry_name(&entry.name) {
                    root.candidates.push(entry.clone());
                }
            }
            Some(("fuzz", _)) => {}
            _ => {}
        }
    }

    pub fn finish(self, now_ms: i64, processes: &ProcessObservation) -> GoCacheFinish {
        let now_secs = now_ms.div_euclid(1000);
        let mut findings = Vec::new();
        let mut roots_with_eligible = HashSet::new();
        for (root_path, root) in self.roots {
            if !root.layout_verified() {
                continue;
            }
            let before = findings.len();
            for entry in &root.candidates {
                let decision = evaluate_candidate(entry, true, now_secs, processes);
                if decision.is_eligible() {
                    findings.push(eligible_finding(entry, &root_path));
                }
            }
            if findings.len() > before {
                roots_with_eligible.insert(root_path);
            }
        }
        findings.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
        GoCacheFinish {
            findings,
            roots_with_eligible,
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

pub fn evaluate_candidate(
    entry: &CatalogEntry,
    layout_verified: bool,
    now_secs: i64,
    processes: &ProcessObservation,
) -> TrimDecision {
    if !layout_verified {
        return TrimDecision::excluded(
            EXCLUDED_LAYOUT,
            "The go-build directory does not match the Go 1.27.3 build-cache layout (README, trim.txt, and 256 two-digit hexadecimal subdirectories). No entry is a trim candidate.",
        );
    }
    if processes.failed {
        return TrimDecision::excluded(
            EXCLUDED_PROCESS_TABLE,
            "The process table could not be read, so Custos cannot confirm that no go process is running. The entry is not eligible.",
        );
    }
    if processes.go_name_observed {
        return TrimDecision::excluded(
            EXCLUDED_GO_PROCESS,
            "A process named go was visible. Concurrent go commands may be using the cache, so the entry is not eligible.",
        );
    }
    if entry.kind != EntryKind::Regular {
        return TrimDecision::excluded(
            EXCLUDED_NOT_REGULAR,
            "Go's trimmer only deletes regular cache files. Directories, symlinks, and other entry kinds stay out of the class.",
        );
    }
    if entry.link_count != 1 {
        return TrimDecision::excluded(
            EXCLUDED_MULTI_LINK,
            "The file has more than one hard link. Go's trimmer only removes single-link entries.",
        );
    }
    if !is_trim_entry_name(&entry.name) {
        return TrimDecision::excluded(
            EXCLUDED_NAME,
            "The name is not 64 hexadecimal digits followed by -a or -d, so it is outside Go's trim set.",
        );
    }
    if !has_hex_byte_parent(&entry.relative_path) {
        return TrimDecision::excluded(
            EXCLUDED_PARENT,
            "The entry is not directly inside a two-digit hexadecimal subdirectory of a go-build cache.",
        );
    }
    let Some(modified_at) = entry.modified_at else {
        return TrimDecision::excluded(
            EXCLUDED_MTIME,
            "The modification time was not available, so age eligibility cannot be checked.",
        );
    };
    if modified_at > now_secs {
        return TrimDecision::excluded(
            EXCLUDED_CLOCK,
            "The modification time is after the scan clock. The clock may have moved backwards, so the entry is not eligible.",
        );
    }
    if now_secs.saturating_sub(modified_at) <= TRIM_AGE_SECONDS {
        return TrimDecision::excluded(
            EXCLUDED_RECENT,
            "The entry is not older than five days plus one hour, so Go's own trimmer would keep it.",
        );
    }
    TrimDecision::Eligible
}

pub fn classify_non_candidate(name: &str, under_fuzz: bool) -> Option<Reason> {
    if under_fuzz {
        return Some(Reason::new(
            EXCLUDED_FUZZ,
            "The fuzz directory is outside the trim class. Go says removing it may make fuzzing less effective until new inputs are found.",
        ));
    }
    match name {
        "README" | "trim.txt" | "testexpire.txt" | "log.txt" => Some(Reason::new(
            EXCLUDED_TOP_LEVEL,
            "Top-level cache markers stay outside the trim class. Go's trimmer and go clean -cache keep them.",
        )),
        "fuzz" => Some(Reason::new(
            EXCLUDED_FUZZ,
            "The fuzz directory is outside the trim class. Go says removing it may make fuzzing less effective until new inputs are found.",
        )),
        _ => None,
    }
}

pub fn is_trim_entry_name(name: &str) -> bool {
    let Some((hash, suffix)) = name.split_once('-') else {
        return false;
    };
    if suffix != "a" && suffix != "d" {
        return false;
    }
    hash.len() == 64 && hash.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn is_hex_byte_dir(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() == 2 && bytes.iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn go_trim_subdir_would_delete(entry: &CatalogEntry, now_secs: i64) -> bool {
    if entry.kind != EntryKind::Regular {
        return false;
    }
    let name = entry.name.as_str();
    if !(name.ends_with("-a") || name.ends_with("-d")) {
        return false;
    }
    let Some(modified_at) = entry.modified_at else {
        return false;
    };
    if modified_at > now_secs {
        return false;
    }
    now_secs.saturating_sub(modified_at) > TRIM_AGE_SECONDS
}

fn has_hex_byte_parent(relative_path: &str) -> bool {
    let Some((parent, _)) = relative_path.rsplit_once('/') else {
        return false;
    };
    let parent_name = parent.rsplit('/').next().unwrap_or(parent);
    is_hex_byte_dir(parent_name)
}

fn eligible_finding(entry: &CatalogEntry, root_path: &str) -> Finding {
    let root_label = if root_path.is_empty() {
        "go-build".to_owned()
    } else {
        root_path.to_owned()
    };
    Finding {
        id: format!(
            "{}|{}|{}|{}",
            FindingKind::GoBuildCacheEntry.as_str(),
            entry.identity.device,
            entry.identity.inode,
            entry.relative_path
        ),
        relative_path: entry.relative_path.clone(),
        kind: FindingKind::GoBuildCacheEntry,
        state: LifecycleState::VerifiedDisposable,
        reasons: vec![Reason::new(
            "eligible.go-cache.trim",
            &format!(
                "This regular file matches Go {PRODUCER_VERSION}'s trim set inside the verified build cache at {root_label}: one link, 64 hex digits ending in -a or -d, under a two-digit hex subdirectory, and older than five days plus one hour. No go process was observed."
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

    fn hash_name(suffix: &str) -> String {
        format!("{}-{suffix}", "a".repeat(64))
    }

    fn entry(
        path: &str,
        kind: EntryKind,
        inode: u64,
        link_count: u64,
        modified_at: Option<i64>,
    ) -> CatalogEntry {
        CatalogEntry {
            sharing: crate::model::BlockSharing::default(),
            relative_path: path.to_owned(),
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            identity: FileIdentity { device: 1, inode },
            kind,
            logical_bytes: if kind == EntryKind::Regular { 32 } else { 0 },
            allocated_bytes: if kind == EntryKind::Regular {
                Some(4096)
            } else {
                None
            },
            link_count,
            modified_at,
            changed_at: modified_at,
            depth: path.matches('/').count() as u32 + u32::from(!path.is_empty()),
        }
    }

    fn verified_cache(now_secs: i64) -> GoBuildCacheReducer {
        let mut reducer = GoBuildCacheReducer::new();
        reducer.observe(&entry("go-build", EntryKind::Directory, 1, 1, Some(now_secs)));
        reducer.observe(&entry("go-build/README", EntryKind::Regular, 2, 1, Some(now_secs)));
        reducer.observe(&entry("go-build/trim.txt", EntryKind::Regular, 3, 1, Some(now_secs)));
        for index in 0u8..=255 {
            let name = format!("{index:02x}");
            reducer.observe(&entry(
                &format!("go-build/{name}"),
                EntryKind::Directory,
                100 + u64::from(index),
                1,
                Some(now_secs),
            ));
        }
        reducer
    }

    #[test]
    fn trim_names_require_lowercase_hex_and_suffix() {
        assert!(is_trim_entry_name(&hash_name("a")));
        assert!(is_trim_entry_name(&hash_name("d")));
        assert!(!is_trim_entry_name(&format!("{}-a", "A".repeat(64))));
        assert!(!is_trim_entry_name(&format!("{}-b", "a".repeat(64))));
        assert!(!is_trim_entry_name(&format!("{}-a", "a".repeat(63))));
        assert!(!is_hex_byte_dir("0G"));
        assert!(is_hex_byte_dir("ff"));
    }

    #[test]
    fn verified_layout_emits_only_age_eligible_regular_files() {
        let now = 1_700_000_000i64;
        let old = now - TRIM_AGE_SECONDS - 1;
        let boundary = now - TRIM_AGE_SECONDS;
        let recent = now - TRIM_AGE_SECONDS + 1;
        let mut reducer = verified_cache(now);
        let eligible = hash_name("a");
        let too_new = hash_name("d");
        let multi = hash_name("a");
        reducer.observe(&entry(
            &format!("go-build/ab/{eligible}"),
            EntryKind::Regular,
            400,
            1,
            Some(old),
        ));
        reducer.observe(&entry(
            &format!("go-build/ab/{too_new}"),
            EntryKind::Regular,
            401,
            1,
            Some(recent),
        ));
        reducer.observe(&entry(
            &format!("go-build/cd/{multi}"),
            EntryKind::Regular,
            402,
            2,
            Some(old),
        ));
        reducer.observe(&entry(
            &format!("go-build/ef/{}", hash_name("d")),
            EntryKind::Directory,
            403,
            1,
            Some(old),
        ));
        reducer.observe(&entry(
            &format!("go-build/aa/{}", hash_name("a")),
            EntryKind::Regular,
            406,
            1,
            Some(boundary),
        ));
        reducer.observe(&entry("go-build/fuzz/x", EntryKind::Regular, 404, 1, Some(old)));
        reducer.observe(&entry("go-build/log.txt", EntryKind::Regular, 405, 1, Some(old)));
        let processes = ProcessObservation::default();
        let finished = reducer.finish(now * 1000, &processes);
        assert!(finished.roots_with_eligible.contains("go-build"));
        assert_eq!(finished.findings.len(), 1);
        assert_eq!(finished.findings[0].relative_path, format!("go-build/ab/{eligible}"));
        assert_eq!(finished.findings[0].kind, FindingKind::GoBuildCacheEntry);
        assert_eq!(finished.findings[0].state, LifecycleState::VerifiedDisposable);
        assert!(finished.findings[0].action.is_executable());
    }

    #[test]
    fn mismatched_layout_yields_no_candidates() {
        let now = 1_700_000_000i64;
        let mut reducer = GoBuildCacheReducer::new();
        reducer.observe(&entry("go-build", EntryKind::Directory, 1, 1, Some(now)));
        reducer.observe(&entry("go-build/README", EntryKind::Regular, 2, 1, Some(now)));
        for index in 0u8..10 {
            let name = format!("{index:02x}");
            reducer.observe(&entry(
                &format!("go-build/{name}"),
                EntryKind::Directory,
                10 + u64::from(index),
                1,
                Some(now),
            ));
        }
        let name = hash_name("a");
        reducer.observe(&entry(
            &format!("go-build/00/{name}"),
            EntryKind::Regular,
            50,
            1,
            Some(now - TRIM_AGE_SECONDS),
        ));
        assert!(reducer
            .finish(now * 1000, &ProcessObservation::default())
            .findings
            .is_empty());
    }

    #[test]
    fn exclusions_cover_process_clock_and_markers() {
        let now = 1_700_000_000i64;
        let old = now - TRIM_AGE_SECONDS;
        let candidate = entry(
            &format!("go-build/ab/{}", hash_name("a")),
            EntryKind::Regular,
            1,
            1,
            Some(old),
        );
        let old_enough = entry(
            &format!("go-build/ab/{}", hash_name("a")),
            EntryKind::Regular,
            1,
            1,
            Some(now - TRIM_AGE_SECONDS - 1),
        );
        assert!(evaluate_candidate(&old_enough, true, now, &ProcessObservation::default()).is_eligible());
        assert!(!evaluate_candidate(&candidate, true, now, &ProcessObservation::default()).is_eligible());
        assert_eq!(
            evaluate_candidate(
                &old_enough,
                true,
                now,
                &ProcessObservation {
                    go_name_observed: true,
                    ..ProcessObservation::default()
                }
            ),
            TrimDecision::excluded(
                EXCLUDED_GO_PROCESS,
                "A process named go was visible. Concurrent go commands may be using the cache, so the entry is not eligible."
            )
        );
        assert_eq!(
            evaluate_candidate(
                &old_enough,
                true,
                now,
                &ProcessObservation {
                    failed: true,
                    ..ProcessObservation::default()
                }
            )
            .is_eligible(),
            false
        );
        let future = entry(
            &format!("go-build/ab/{}", hash_name("a")),
            EntryKind::Regular,
            2,
            1,
            Some(now + 10),
        );
        assert_eq!(
            evaluate_candidate(&future, true, now, &ProcessObservation::default()),
            TrimDecision::excluded(
                EXCLUDED_CLOCK,
                "The modification time is after the scan clock. The clock may have moved backwards, so the entry is not eligible."
            )
        );
        assert_eq!(
            classify_non_candidate("README", false).map(|reason| reason.code),
            Some(EXCLUDED_TOP_LEVEL.to_owned())
        );
        assert_eq!(
            classify_non_candidate("input", true).map(|reason| reason.code),
            Some(EXCLUDED_FUZZ.to_owned())
        );
    }

    #[test]
    fn root_named_go_build_is_supported() {
        let now = 1_700_000_000i64;
        let old = now - TRIM_AGE_SECONDS - 1;
        let mut reducer = GoBuildCacheReducer::new();
        reducer.observe(&CatalogEntry {
            sharing: crate::model::BlockSharing::default(),
            relative_path: String::new(),
            name: "go-build".to_owned(),
            identity: FileIdentity { device: 1, inode: 1 },
            kind: EntryKind::Directory,
            logical_bytes: 0,
            allocated_bytes: None,
            link_count: 1,
            modified_at: Some(now),
            changed_at: Some(now),
            depth: 0,
        });
        reducer.observe(&entry("README", EntryKind::Regular, 2, 1, Some(now)));
        reducer.observe(&entry("trim.txt", EntryKind::Regular, 3, 1, Some(now)));
        for index in 0u8..=255 {
            let name = format!("{index:02x}");
            reducer.observe(&entry(&name, EntryKind::Directory, 100 + u64::from(index), 1, Some(now)));
        }
        let name = hash_name("a");
        reducer.observe(&entry(
            &format!("ab/{name}"),
            EntryKind::Regular,
            400,
            1,
            Some(old),
        ));
        let finished = reducer.finish(now * 1000, &ProcessObservation::default());
        assert!(finished.roots_with_eligible.contains(""));
        assert_eq!(finished.findings.len(), 1);
        assert_eq!(finished.findings[0].relative_path, format!("ab/{name}"));
    }

    #[test]
    fn longest_go_build_root_wins_over_empty_root() {
        let now = 1_700_000_000i64;
        let old = now - TRIM_AGE_SECONDS - 1;
        let mut reducer = GoBuildCacheReducer::new();
        reducer.observe(&CatalogEntry {
            sharing: crate::model::BlockSharing::default(),
            relative_path: String::new(),
            name: "go-build".to_owned(),
            identity: FileIdentity { device: 1, inode: 1 },
            kind: EntryKind::Directory,
            logical_bytes: 0,
            allocated_bytes: None,
            link_count: 1,
            modified_at: Some(now),
            changed_at: Some(now),
            depth: 0,
        });
        reducer.observe(&entry("nested/go-build", EntryKind::Directory, 2, 1, Some(now)));
        reducer.observe(&entry("nested/go-build/README", EntryKind::Regular, 3, 1, Some(now)));
        reducer.observe(&entry("nested/go-build/trim.txt", EntryKind::Regular, 4, 1, Some(now)));
        for index in 0u8..=255 {
            let name = format!("{index:02x}");
            reducer.observe(&entry(
                &format!("nested/go-build/{name}"),
                EntryKind::Directory,
                100 + u64::from(index),
                1,
                Some(now),
            ));
        }
        let name = hash_name("a");
        reducer.observe(&entry(
            &format!("nested/go-build/ab/{name}"),
            EntryKind::Regular,
            400,
            1,
            Some(old),
        ));
        let finished = reducer.finish(now * 1000, &ProcessObservation::default());
        assert!(finished.roots_with_eligible.contains("nested/go-build"));
        assert_eq!(finished.findings.len(), 1);
        assert_eq!(
            finished.findings[0].relative_path,
            format!("nested/go-build/ab/{name}")
        );
    }

    #[test]
    fn eligible_set_matches_go_trim_on_the_same_fixture() {
        let now = 1_700_000_000i64;
        let old = now - TRIM_AGE_SECONDS - 1;
        let boundary = now - TRIM_AGE_SECONDS;
        let recent = now - 60;
        let mut reducer = verified_cache(now);
        let rows = [
            ("go-build/ab", hash_name("a"), EntryKind::Regular, 1u64, Some(old), true),
            ("go-build/ab", hash_name("d"), EntryKind::Regular, 1, Some(old), true),
            ("go-build/cd", hash_name("a"), EntryKind::Regular, 1, Some(boundary), false),
            ("go-build/cd", hash_name("d"), EntryKind::Regular, 1, Some(recent), false),
            ("go-build/ef", hash_name("a"), EntryKind::Regular, 2, Some(old), false),
            ("go-build/ef", hash_name("d"), EntryKind::Directory, 1, Some(old), false),
            ("go-build/11", format!("{}-a", "0".repeat(63)), EntryKind::Regular, 1, Some(old), false),
        ];
        let mut inode = 500u64;
        let mut expected = Vec::new();
        for (parent, name, kind, links, mtime, want_eligible) in &rows {
            let path = format!("{parent}/{name}");
            let item = entry(&path, *kind, inode, *links, *mtime);
            inode += 1;
            let in_class = item.kind == EntryKind::Regular
                && item.link_count == 1
                && is_trim_entry_name(&item.name)
                && has_hex_byte_parent(&item.relative_path);
            let go_would = go_trim_subdir_would_delete(&item, now);
            assert_eq!(*want_eligible, in_class && go_would, "{path}");
            if *want_eligible {
                expected.push(path);
            }
            reducer.observe(&item);
        }
        expected.sort();
        let finished = reducer.finish(now * 1000, &ProcessObservation::default());
        let mut got: Vec<String> = finished
            .findings
            .iter()
            .map(|finding| finding.relative_path.clone())
            .collect();
        got.sort();
        assert_eq!(got, expected);

        let mut busy = verified_cache(now);
        for (parent, name, kind, links, mtime, _) in &rows {
            busy.observe(&entry(&format!("{parent}/{name}"), *kind, inode, *links, *mtime));
            inode += 1;
        }
        let blocked = busy.finish(
            now * 1000,
            &ProcessObservation {
                go_name_observed: true,
                ..ProcessObservation::default()
            },
        );
        assert!(blocked.findings.is_empty());
        assert!(blocked.roots_with_eligible.is_empty());
    }
}
