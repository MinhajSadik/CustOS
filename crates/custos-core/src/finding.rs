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
    ClaudeScratchpad,
    SourceControlLink,
    Backup,
    SyncRoot,
}

impl FindingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SourceControlDirectory => "sourceControlDirectory",
            Self::PackageOrBuildDirectory => "packageOrBuildDirectory",
            Self::CredentialFile => "credentialFile",
            Self::DatabaseFile => "databaseFile",
            Self::ClaudeDirectory => "claudeDirectory",
            Self::CodexDirectory => "codexDirectory",
            Self::ClaudeScratchpad => "claudeScratchpad",
            Self::SourceControlLink => "sourceControlLink",
            Self::Backup => "backup",
            Self::SyncRoot => "syncRoot",
        }
    }

    pub fn is_claude(self) -> bool {
        matches!(self, Self::ClaudeDirectory | Self::ClaudeScratchpad)
    }

    pub fn is_codex(self) -> bool {
        matches!(self, Self::CodexDirectory)
    }

    pub fn is_protected_owner(self) -> bool {
        !matches!(self, Self::PackageOrBuildDirectory)
    }

    pub fn requires_directory(self) -> bool {
        matches!(
            self,
            Self::SourceControlDirectory
                | Self::ClaudeDirectory
                | Self::CodexDirectory
                | Self::PackageOrBuildDirectory
                | Self::ClaudeScratchpad
        )
    }
}

pub const MUTATION_NOT_QUALIFIED_CODE: &str = "action.unavailable.mutation-not-qualified";
pub const MUTATION_NOT_QUALIFIED_DETAIL: &str = "Custos cannot move, quarantine, or delete this item. Safe mutation and recovery have not been qualified.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlannedAction {
    Unavailable { reason: Reason },
}

impl PlannedAction {
    pub fn mutation_not_qualified() -> Self {
        Self::Unavailable {
            reason: Reason::new(MUTATION_NOT_QUALIFIED_CODE, MUTATION_NOT_QUALIFIED_DETAIL),
        }
    }

    pub fn is_executable(&self) -> bool {
        match self {
            Self::Unavailable { .. } => false,
        }
    }

    pub fn explanation(&self) -> &str {
        match self {
            Self::Unavailable { reason } => &reason.detail,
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
