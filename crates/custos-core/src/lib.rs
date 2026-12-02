#![forbid(unsafe_code)]

pub mod capability;
pub mod contract;
pub mod coverage;
pub mod finding;
pub mod inventory;
pub mod model;
pub mod plan;
pub mod preview;
pub mod reducer;
pub mod rules;
pub mod snapshot;
mod text;

pub use capability::{Capability, CapabilityStatus};
pub use contract::*;
pub use coverage::{CoverageGap, CoverageNote, HostFacts, ProcessObservation, VolumeReading};
pub use finding::{Finding, FindingKind, LifecycleState, PlannedAction, Reason};
pub use inventory::{ActivityEvidence, AgentCount, AgentFamily, AgentLayout, AgentReducer, AgentReport};
pub use model::{
    BlockSharing, CatalogEntry, DirectoryJob, EntryKind, FileIdentity, PathScope, RootState, ScanBudget,
    StorageTotals, TotalsAccumulator,
};
pub use plan::{CleanupPlan, PLAN_STATEMENT, PlanExclusions};
pub use preview::{PreviewStatus, PreviewValidity, Revalidation, SnapshotCoverage};
pub use reducer::{FindingReducer, apply_activity};
pub use rules::{NameRule, ScratchpadRule};
pub use snapshot::ScanSnapshot;
