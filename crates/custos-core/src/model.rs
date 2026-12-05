use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::contract::{
    DEFAULT_SCAN_DEPTH, MAXIMUM_CATALOG_ENTRIES, MAXIMUM_DIRECTORY_WORKERS, MAXIMUM_SCAN_DEPTH,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FileIdentity {
    pub device: u64,
    pub inode: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFingerprint {
    pub device: u64,
    pub inode: u64,
    pub size: u64,
    pub modified_at: i64,
}

impl FileFingerprint {
    pub fn identity(self) -> FileIdentity {
        FileIdentity {
            device: self.device,
            inode: self.inode,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootState {
    pub identity: FileIdentity,
    pub permissions: u32,
    pub owner: u32,
    pub group: u32,
    pub effective_access: u8,
}

impl RootState {
    pub const READ: u8 = 0b100;
    pub const WRITE: u8 = 0b010;
    pub const SEARCH: u8 = 0b001;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EntryKind {
    Regular,
    Directory,
    Symlink,
    Other,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockSharing {
    pub private_bytes: Option<i64>,
    pub may_share_blocks: Option<bool>,
}

impl BlockSharing {
    pub fn none_allocated() -> Self {
        Self {
            private_bytes: Some(0),
            may_share_blocks: Some(false),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub relative_path: String,
    pub name: String,
    pub identity: FileIdentity,
    pub kind: EntryKind,
    pub logical_bytes: i64,
    pub allocated_bytes: Option<i64>,
    pub link_count: u64,
    pub modified_at: Option<i64>,
    pub changed_at: Option<i64>,
    pub depth: u32,
    pub sharing: BlockSharing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryJob {
    pub relative_path: String,
    pub depth: u32,
    pub identity: FileIdentity,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageTotals {
    pub named_logical_bytes: i64,
    pub unique_logical_bytes: i64,
    pub unique_allocated_bytes: i64,
    pub regular_names: u64,
    pub unique_regular_files: u64,
    pub directories: u64,
    pub symlinks: u64,
    pub other_entries: u64,
    pub allocation_unknown: u64,
    pub unique_private_bytes: i64,
    pub private_size_unknown: u64,
    pub may_share_block_files: u64,
    pub share_flag_unknown: u64,
}

#[derive(Debug, Default)]
pub struct TotalsAccumulator {
    totals: StorageTotals,
    seen_regular_files: HashSet<FileIdentity>,
}

impl TotalsAccumulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn include(&mut self, entry: &CatalogEntry) {
        let totals = &mut self.totals;
        match entry.kind {
            EntryKind::Regular => {
                totals.regular_names += 1;
                totals.named_logical_bytes = totals.named_logical_bytes.saturating_add(entry.logical_bytes);
                if self.seen_regular_files.insert(entry.identity) {
                    totals.unique_regular_files += 1;
                    totals.unique_logical_bytes =
                        totals.unique_logical_bytes.saturating_add(entry.logical_bytes);
                    match entry.allocated_bytes {
                        Some(allocated) => {
                            totals.unique_allocated_bytes =
                                totals.unique_allocated_bytes.saturating_add(allocated);
                        }
                        None => totals.allocation_unknown += 1,
                    }
                    match entry.sharing.private_bytes {
                        Some(private) => {
                            totals.unique_private_bytes = totals.unique_private_bytes.saturating_add(private);
                        }
                        None => totals.private_size_unknown += 1,
                    }
                    match entry.sharing.may_share_blocks {
                        Some(true) => totals.may_share_block_files += 1,
                        Some(false) => {}
                        None => totals.share_flag_unknown += 1,
                    }
                }
            }
            EntryKind::Directory => totals.directories += 1,
            EntryKind::Symlink => totals.symlinks += 1,
            EntryKind::Other => totals.other_entries += 1,
        }
    }

    pub fn totals(&self) -> StorageTotals {
        self.totals
    }

    pub fn finish(self) -> StorageTotals {
        self.totals
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanBudget {
    max_entries: usize,
    max_depth: u32,
    max_directory_workers: usize,
}

impl ScanBudget {
    pub fn new(max_entries: usize, max_depth: u32, max_directory_workers: usize) -> Self {
        Self {
            max_entries: max_entries.clamp(1, MAXIMUM_CATALOG_ENTRIES),
            max_depth: max_depth.min(MAXIMUM_SCAN_DEPTH),
            max_directory_workers: max_directory_workers.clamp(1, MAXIMUM_DIRECTORY_WORKERS),
        }
    }

    pub fn read_only_default() -> Self {
        Self::new(
            MAXIMUM_CATALOG_ENTRIES,
            DEFAULT_SCAN_DEPTH,
            MAXIMUM_DIRECTORY_WORKERS,
        )
    }

    pub fn max_entries(&self) -> usize {
        self.max_entries
    }

    pub fn max_depth(&self) -> u32 {
        self.max_depth
    }

    pub fn max_directory_workers(&self) -> usize {
        self.max_directory_workers
    }
}

impl Default for ScanBudget {
    fn default() -> Self {
        Self::read_only_default()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PathScope;

impl PathScope {
    pub fn covers(path: &str, prefix: &str) -> bool {
        if prefix == "." {
            return path.is_empty();
        }
        if prefix.is_empty() {
            return !path.is_empty();
        }
        path == prefix
            || (path.len() > prefix.len()
                && path.starts_with(prefix)
                && path.as_bytes().get(prefix.len()) == Some(&b'/'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::MUTATION_ENABLED;

    fn regular(path: &str, identity: FileIdentity, logical: i64, allocated: Option<i64>) -> CatalogEntry {
        CatalogEntry {
            sharing: BlockSharing::default(),
            relative_path: path.to_owned(),
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            identity,
            kind: EntryKind::Regular,
            logical_bytes: logical,
            allocated_bytes: allocated,
            link_count: 1,
            modified_at: None,
            changed_at: None,
            depth: 1,
        }
    }

    #[test]
    fn path_scope_does_not_confuse_prefixes() {
        assert!(PathScope::covers("node_modules/leftpad", "node_modules"));
        assert!(PathScope::covers("node_modules", "node_modules"));
        assert!(!PathScope::covers("node_modules_backup", "node_modules"));
        assert!(PathScope::covers("src/main.swift", ""));
        assert!(!PathScope::covers("", ""));
        assert!(PathScope::covers("", "."));
        assert!(!PathScope::covers("src", "."));
    }

    #[test]
    fn budget_clamps_workers_and_entries() {
        let budget = ScanBudget::new(5_000_000, 10_000, 8);
        assert_eq!(budget.max_entries(), MAXIMUM_CATALOG_ENTRIES);
        assert_eq!(budget.max_directory_workers(), 2);
        assert_eq!(budget.max_depth(), MAXIMUM_SCAN_DEPTH);
        let floor = ScanBudget::new(0, 0, 0);
        assert_eq!(floor.max_entries(), 1);
        assert_eq!(floor.max_directory_workers(), 1);
        assert_eq!(floor.max_depth(), 0);
        assert_eq!(ScanBudget::read_only_default().max_depth(), DEFAULT_SCAN_DEPTH);
        let mutation_enabled = MUTATION_ENABLED;
        assert!(mutation_enabled);
    }

    #[test]
    fn unique_bytes_ignore_extra_hard_link_names() {
        let mut totals = TotalsAccumulator::new();
        let identity = FileIdentity { device: 1, inode: 9 };
        totals.include(&regular("a", identity, 100, Some(80)));
        totals.include(&regular("b", identity, 100, Some(80)));
        totals.include(&regular("c", FileIdentity { device: 1, inode: 10 }, 5, None));
        let totals = totals.finish();
        assert_eq!(totals.named_logical_bytes, 205);
        assert_eq!(totals.unique_logical_bytes, 105);
        assert_eq!(totals.unique_allocated_bytes, 80);
        assert_eq!(totals.unique_regular_files, 2);
        assert_eq!(totals.allocation_unknown, 1);
    }

    #[test]
    fn private_bytes_and_shared_files_are_counted_once_per_identity() {
        let shared = BlockSharing {
            private_bytes: Some(4096),
            may_share_blocks: Some(true),
        };
        let unshared = BlockSharing {
            private_bytes: Some(8192),
            may_share_blocks: Some(false),
        };
        let identity = FileIdentity { device: 1, inode: 20 };
        let mut totals = TotalsAccumulator::new();
        for (path, file, sharing) in [
            ("clone", identity, shared),
            ("clone-link", identity, shared),
            ("plain", FileIdentity { device: 1, inode: 21 }, unshared),
            (
                "unknown",
                FileIdentity { device: 1, inode: 22 },
                BlockSharing::default(),
            ),
            (
                "empty",
                FileIdentity { device: 1, inode: 23 },
                BlockSharing::none_allocated(),
            ),
        ] {
            let mut entry = regular(path, file, 16384, Some(16384));
            entry.sharing = sharing;
            totals.include(&entry);
        }
        let totals = totals.finish();
        assert_eq!(totals.unique_private_bytes, 4096 + 8192);
        assert_eq!(totals.private_size_unknown, 1);
        assert_eq!(totals.may_share_block_files, 1);
        assert_eq!(totals.share_flag_unknown, 1);
    }

    #[test]
    fn byte_totals_saturate_instead_of_wrapping() {
        let mut totals = TotalsAccumulator::new();
        totals.include(&regular(
            "a",
            FileIdentity { device: 1, inode: 1 },
            i64::MAX,
            Some(i64::MAX),
        ));
        totals.include(&regular(
            "b",
            FileIdentity { device: 1, inode: 2 },
            i64::MAX,
            Some(i64::MAX),
        ));
        let totals = totals.finish();
        assert_eq!(totals.named_logical_bytes, i64::MAX);
        assert_eq!(totals.unique_allocated_bytes, i64::MAX);
    }
}
