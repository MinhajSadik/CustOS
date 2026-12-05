use serde::{Deserialize, Serialize};

use crate::model::FileIdentity;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Reason {
    pub code: String,
    pub detail: String,
}

impl Reason {
    pub fn new(code: &str, detail: &str) -> Self {
        Self {
            code: code.to_owned(),
            detail: detail.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LifecycleState {
    Retained,
    ReviewRequired,
    ActiveHold,
    Unknown,
    VerifiedDisposable,
}

impl LifecycleState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Retained => "retained",
            Self::ReviewRequired => "reviewRequired",
            Self::ActiveHold => "activeHold",
            Self::Unknown => "unknown",
            Self::VerifiedDisposable => "verifiedDisposable",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Retained => "Protected",
            Self::ReviewRequired => "Review only",
            Self::ActiveHold => "Active hold",
            Self::Unknown => "Unknown",
            Self::VerifiedDisposable => "Disposable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FindingKind {
    SourceControlDirectory,
    PackageOrBuildDirectory,
    CredentialFile,
    DatabaseFile,
    ClaudeDirectory,
    CodexDirectory,
    CopilotDirectory,
    ClaudeScratchpad,
    SourceControlLink,
    Backup,
    SyncRoot,
    GoBuildCacheEntry,
    ApplicationCacheDirectory,
    HomebrewCachePruneEntry,
}

impl FindingKind {
    pub const ALL: [FindingKind; 14] = [
        Self::SourceControlDirectory,
        Self::PackageOrBuildDirectory,
        Self::CredentialFile,
        Self::DatabaseFile,
        Self::ClaudeDirectory,
        Self::CodexDirectory,
        Self::CopilotDirectory,
        Self::ClaudeScratchpad,
        Self::SourceControlLink,
        Self::Backup,
        Self::SyncRoot,
        Self::GoBuildCacheEntry,
        Self::ApplicationCacheDirectory,
        Self::HomebrewCachePruneEntry,
    ];

    pub fn from_identifier(identifier: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == identifier)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::SourceControlDirectory => "sourceControlDirectory",
            Self::PackageOrBuildDirectory => "packageOrBuildDirectory",
            Self::CredentialFile => "credentialFile",
            Self::DatabaseFile => "databaseFile",
            Self::ClaudeDirectory => "claudeDirectory",
            Self::CodexDirectory => "codexDirectory",
            Self::CopilotDirectory => "copilotDirectory",
            Self::ClaudeScratchpad => "claudeScratchpad",
            Self::SourceControlLink => "sourceControlLink",
            Self::Backup => "backup",
            Self::SyncRoot => "syncRoot",
            Self::GoBuildCacheEntry => "goBuildCacheEntry",
            Self::ApplicationCacheDirectory => "applicationCacheDirectory",
            Self::HomebrewCachePruneEntry => "homebrewCachePruneEntry",
        }
    }

    pub fn is_claude(self) -> bool {
        matches!(self, Self::ClaudeDirectory | Self::ClaudeScratchpad)
    }

    pub fn is_codex(self) -> bool {
        matches!(self, Self::CodexDirectory)
    }

    pub fn is_copilot(self) -> bool {
        matches!(self, Self::CopilotDirectory)
    }

    pub fn is_go_build_cache(self) -> bool {
        matches!(self, Self::GoBuildCacheEntry)
    }

    pub fn is_homebrew_cache(self) -> bool {
        matches!(self, Self::HomebrewCachePruneEntry)
    }

    pub fn is_protected_owner(self) -> bool {
        !matches!(
            self,
            Self::PackageOrBuildDirectory
                | Self::ApplicationCacheDirectory
                | Self::HomebrewCachePruneEntry
        )
    }

    pub fn requires_directory(self) -> bool {
        matches!(
            self,
            Self::SourceControlDirectory
                | Self::ClaudeDirectory
                | Self::CodexDirectory
                | Self::CopilotDirectory
                | Self::PackageOrBuildDirectory
                | Self::ClaudeScratchpad
                | Self::ApplicationCacheDirectory
        )
    }
}

pub const MUTATION_NOT_QUALIFIED_CODE: &str = "action.unavailable.mutation-not-qualified";
pub const MUTATION_NOT_QUALIFIED_DETAIL: &str = "Custos cannot move, quarantine, or delete this item. Safe mutation and recovery have not been qualified.";

pub const MOVE_TO_CUSTODY_DETAIL: &str =
    "Move this item into recoverable custody on the same volume. A move does not free space.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlannedAction {
    Unavailable { reason: Reason },
    Move,
}

impl PlannedAction {
    pub fn mutation_not_qualified() -> Self {
        Self::Unavailable {
            reason: Reason::new(MUTATION_NOT_QUALIFIED_CODE, MUTATION_NOT_QUALIFIED_DETAIL),
        }
    }

    pub fn move_to_custody() -> Self {
        Self::Move
    }

    pub fn is_executable(&self) -> bool {
        match self {
            Self::Unavailable { .. } => false,
            Self::Move => true,
        }
    }

    pub fn explanation(&self) -> &str {
        match self {
            Self::Unavailable { reason } => &reason.detail,
            Self::Move => MOVE_TO_CUSTODY_DETAIL,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub id: String,
    pub relative_path: String,
    pub kind: FindingKind,
    pub state: LifecycleState,
    pub reasons: Vec<Reason>,
    pub item_count: u64,
    pub named_logical_bytes: i64,
    pub named_allocated_bytes: i64,
    pub allocation_complete: bool,
    pub shared_link: bool,
    pub action: PlannedAction,
    pub identity: FileIdentity,
    pub rule_version: String,
}

impl Finding {
    pub fn display_path(&self) -> &str {
        if self.relative_path.is_empty() {
            "(granted folder)"
        } else {
            &self.relative_path
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_identifiers_are_stable_unique_and_match_the_serialized_form() {
        let mut seen = std::collections::HashSet::new();
        for kind in FindingKind::ALL {
            assert!(seen.insert(kind.as_str()), "{kind:?}");
            assert_eq!(FindingKind::from_identifier(kind.as_str()), Some(kind));
            assert_eq!(
                serde_json::to_value(kind).expect("serialize"),
                serde_json::Value::String(kind.as_str().to_owned())
            );
        }
        assert_eq!(FindingKind::from_identifier("PackageOrBuildDirectory"), None);
        assert_eq!(FindingKind::from_identifier("futureKind"), None);
        assert_eq!(
            FindingKind::PackageOrBuildDirectory.as_str(),
            "packageOrBuildDirectory"
        );
    }

    #[test]
    fn every_kind_is_listed_once_in_order() {
        fn position(kind: FindingKind) -> usize {
            match kind {
                FindingKind::SourceControlDirectory => 0,
                FindingKind::PackageOrBuildDirectory => 1,
                FindingKind::CredentialFile => 2,
                FindingKind::DatabaseFile => 3,
                FindingKind::ClaudeDirectory => 4,
                FindingKind::CodexDirectory => 5,
                FindingKind::CopilotDirectory => 6,
                FindingKind::ClaudeScratchpad => 7,
                FindingKind::SourceControlLink => 8,
                FindingKind::Backup => 9,
                FindingKind::SyncRoot => 10,
                FindingKind::GoBuildCacheEntry => 11,
                FindingKind::ApplicationCacheDirectory => 12,
                FindingKind::HomebrewCachePruneEntry => 13,
            }
        }
        for (index, kind) in FindingKind::ALL.into_iter().enumerate() {
            assert_eq!(position(kind), index);
        }
    }
}
