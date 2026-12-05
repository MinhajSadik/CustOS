use serde::Serialize;

use crate::contract::RULE_VERSION;
use crate::coverage::{CoverageGap, ProcessObservation};
use crate::finding::Reason;
use crate::inventory::AgentFamily;
use crate::model::RootState;
use crate::snapshot::ScanSnapshot;

pub const EXECUTION_REVALIDATION_CODE: &str = "execution.revalidation-required";
pub const EXECUTION_REVALIDATION_DETAIL: &str = "No cleanup can run from this preview. A future cleanup must check identity, authorization, classification, activity, and recovery again at the moment it acts.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SnapshotCoverage {
    None,
    Complete,
    Partial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PreviewValidity {
    NoScan,
    Current,
    Outdated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Revalidation {
    pub root_state: Option<RootState>,
    pub processes: ProcessObservation,
}

impl Revalidation {
    pub fn at_scan(snapshot: &ScanSnapshot) -> Self {
        Self {
            root_state: snapshot.root_state,
            processes: snapshot.processes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewStatus {
    pub snapshot_id: Option<u64>,
    pub scanned_at_ms: Option<i64>,
    pub coverage: SnapshotCoverage,
    pub validity: PreviewValidity,
    pub reasons: Vec<Reason>,
    pub preview_revision: u64,
    pub checked_at_ms: i64,
    pub execution_eligible: bool,
    pub execution_reason: Reason,
}

fn uses_family(snapshot: &ScanSnapshot, family: AgentFamily) -> bool {
    let in_findings = snapshot.findings.iter().any(|finding| match family {
        AgentFamily::ClaudeCode => finding.kind.is_claude(),
        AgentFamily::Codex => finding.kind.is_codex(),
        AgentFamily::CopilotCli => finding.kind.is_copilot(),
    });
    in_findings || snapshot.agents.iter().any(|agent| agent.family == family)
}

fn uses_go_cache(snapshot: &ScanSnapshot) -> bool {
    snapshot.processes.go_name_observed
        || snapshot
            .findings
            .iter()
            .any(|finding| finding.kind.is_go_build_cache())
}

fn activity_changed(snapshot: &ScanSnapshot, current: ProcessObservation) -> bool {
    let before = snapshot.processes;
    let claude = uses_family(snapshot, AgentFamily::ClaudeCode);
    let codex = uses_family(snapshot, AgentFamily::Codex);
    let copilot = uses_family(snapshot, AgentFamily::CopilotCli);
    let go_cache = uses_go_cache(snapshot);
    if !claude && !codex && !copilot && !go_cache {
        return false;
    }
    before.failed != current.failed
        || (claude && before.claude_name_observed != current.claude_name_observed)
        || (codex && before.codex_name_observed != current.codex_name_observed)
        || (copilot && before.copilot_name_observed != current.copilot_name_observed)
        || (go_cache && before.go_name_observed != current.go_name_observed)
}

impl PreviewStatus {
    pub fn evaluate(
        snapshot: Option<(&ScanSnapshot, u64)>,
        preview_revision: u64,
        current: Revalidation,
        checked_at_ms: i64,
    ) -> Self {
        let execution_reason = Reason::new(EXECUTION_REVALIDATION_CODE, EXECUTION_REVALIDATION_DETAIL);
        let Some((snapshot, snapshot_id)) = snapshot else {
            return Self {
                snapshot_id: None,
                scanned_at_ms: None,
                coverage: SnapshotCoverage::None,
                validity: PreviewValidity::NoScan,
                reasons: vec![Reason::new(
                    "freshness.no-scan",
                    "This folder has not been scanned since Custos opened, so there is no preview.",
                )],
                preview_revision,
                checked_at_ms,
                execution_eligible: false,
                execution_reason,
            };
        };
        let mut reasons = Vec::new();
        let coverage = if snapshot.is_complete() {
            SnapshotCoverage::Complete
        } else {
            if snapshot.gaps.contains(&CoverageGap::Cancelled) {
                reasons.push(Reason::new(
                    "freshness.cancelled",
                    "The scan was cancelled before it finished, so this preview covers only part of the folder.",
                ));
            }
            reasons.push(Reason::new(
                "freshness.partial",
                "The scan did not cover everything in the folder. Items it could not reach are not in this preview.",
            ));
            SnapshotCoverage::Partial
        };
        let mut outdated = false;
        if snapshot.rule_version != RULE_VERSION {
            outdated = true;
            reasons.push(Reason::new(
                "freshness.rules-changed",
                "The scan used a different rule set from this version of Custos. Scan again to apply the current rules.",
            ));
        }
        match (snapshot.root_state, current.root_state) {
            (Some(before), Some(now)) if before.identity != now.identity => {
                outdated = true;
                reasons.push(Reason::new(
                    "freshness.root-changed",
                    "The granted folder was replaced by a different folder after the scan. Scan again before relying on this preview.",
                ));
            }
            (Some(before), Some(now)) if before != now => {
                outdated = true;
                reasons.push(Reason::new(
                    "freshness.root-permissions-changed",
                    "The granted folder's permissions, access control list, or owner changed after the scan, so what Custos can see inside it may be different. Scan again to update.",
                ));
            }
            (Some(_), None) => {
                outdated = true;
                reasons.push(Reason::new(
                    "freshness.root-unavailable",
                    "Custos can no longer open the granted folder. It may have been moved, deleted, or had its permissions changed.",
                ));
            }
            (None, Some(_)) => {
                outdated = true;
                reasons.push(Reason::new(
                    "freshness.root-available",
                    "The granted folder could not be opened during the scan but can be opened now. Scan again to see its contents.",
                ));
            }
            _ => {}
        }
        if activity_changed(snapshot, current.processes) {
            outdated = true;
            reasons.push(Reason::new(
                "freshness.activity-changed",
                "Agent process activity has changed since the scan, so which items are on active hold may be different. Scan again to update.",
            ));
        }
        reasons.push(Reason::new(
            "freshness.not-watched",
            "Custos does not watch folders. Files added, changed, or removed after the scan are not reflected until you scan again.",
        ));
        Self {
            snapshot_id: Some(snapshot_id),
            scanned_at_ms: Some(snapshot.scanned_at_ms),
            coverage,
            validity: if outdated {
                PreviewValidity::Outdated
            } else {
                PreviewValidity::Current
            },
            reasons,
            preview_revision,
            checked_at_ms,
            execution_eligible: false,
            execution_reason,
        }
    }

    pub fn has_reason(&self, code: &str) -> bool {
        self.reasons.iter().any(|reason| reason.code == code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::{HostFacts, VolumeReading};
    use crate::finding::{Finding, FindingKind, LifecycleState, PlannedAction};
    use crate::model::{FileIdentity, TotalsAccumulator};

    const ROOT: RootState = RootState {
        identity: FileIdentity { device: 1, inode: 2 },
        permissions: 0o755,
        owner: 501,
        group: 20,
        effective_access: RootState::READ | RootState::WRITE | RootState::SEARCH,
    };

    fn snapshot(kinds: &[FindingKind], gaps: Vec<CoverageGap>) -> ScanSnapshot {
        ScanSnapshot {
            root_path: "/r".to_owned(),
            scanned_at_ms: 1_000,
            totals: TotalsAccumulator::new().finish(),
            findings: kinds
                .iter()
                .enumerate()
                .map(|(index, kind)| Finding {
                    id: format!("f{index}"),
                    relative_path: format!("f{index}"),
                    kind: *kind,
                    state: LifecycleState::Retained,
                    reasons: Vec::new(),
                    item_count: 1,
                    named_logical_bytes: 1,
                    named_allocated_bytes: 1,
                    allocation_complete: true,
                    shared_link: false,
                    action: PlannedAction::mutation_not_qualified(),
                    identity: FileIdentity {
                        device: 1,
                        inode: 10 + index as u64,
                    },
                    rule_version: RULE_VERSION.to_owned(),
                })
                .collect(),
            agents: Vec::new(),
            gaps,
            notes: Vec::new(),
            visited_entries: 3,
            peak_directory_workers: 1,
            rule_version: RULE_VERSION.to_owned(),
            volume: VolumeReading::default(),
            host: HostFacts::default(),
            root_state: Some(ROOT),
            processes: ProcessObservation::default(),
        }
    }

    fn same_as_scan(snapshot: &ScanSnapshot) -> Revalidation {
        Revalidation::at_scan(snapshot)
    }

    #[test]
    fn no_snapshot_means_no_preview_and_never_execution() {
        let status = PreviewStatus::evaluate(
            None,
            4,
            Revalidation {
                root_state: Some(ROOT),
                processes: ProcessObservation::default(),
            },
            9,
        );
        assert_eq!(status.validity, PreviewValidity::NoScan);
        assert_eq!(status.coverage, SnapshotCoverage::None);
        assert_eq!(status.snapshot_id, None);
        assert!(!status.execution_eligible);
        assert_eq!(status.execution_reason.code, EXECUTION_REVALIDATION_CODE);
    }

    #[test]
    fn unchanged_evidence_is_current_but_discloses_that_folders_are_not_watched() {
        let scanned = snapshot(&[FindingKind::CredentialFile], Vec::new());
        let status = PreviewStatus::evaluate(Some((&scanned, 7)), 3, same_as_scan(&scanned), 2_000);
        assert_eq!(status.validity, PreviewValidity::Current);
        assert_eq!(status.coverage, SnapshotCoverage::Complete);
        assert_eq!(status.snapshot_id, Some(7));
        assert_eq!(status.scanned_at_ms, Some(1_000));
        assert_eq!(status.preview_revision, 3);
        assert!(status.has_reason("freshness.not-watched"));
        assert!(!status.execution_eligible);
        let again = PreviewStatus::evaluate(Some((&scanned, 7)), 3, same_as_scan(&scanned), 2_000);
        assert_eq!(status, again);
    }

    #[test]
    fn partial_and_cancelled_scans_are_never_complete() {
        let partial = snapshot(&[], vec![CoverageGap::EntryBudget]);
        let status = PreviewStatus::evaluate(Some((&partial, 1)), 0, same_as_scan(&partial), 0);
        assert_eq!(status.coverage, SnapshotCoverage::Partial);
        assert!(status.has_reason("freshness.partial"));
        let cancelled = snapshot(&[], vec![CoverageGap::Cancelled]);
        let status = PreviewStatus::evaluate(Some((&cancelled, 2)), 0, same_as_scan(&cancelled), 0);
        assert_eq!(status.coverage, SnapshotCoverage::Partial);
        assert!(status.has_reason("freshness.cancelled"));
    }

    #[test]
    fn a_replaced_missing_or_newly_readable_root_makes_the_preview_outdated() {
        let scanned = snapshot(&[], Vec::new());
        let replaced = Revalidation {
            root_state: Some(RootState {
                identity: FileIdentity { device: 1, inode: 3 },
                ..ROOT
            }),
            ..same_as_scan(&scanned)
        };
        let status = PreviewStatus::evaluate(Some((&scanned, 1)), 0, replaced, 0);
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.root-changed"));
        assert!(!status.has_reason("freshness.root-permissions-changed"));
        let locked = Revalidation {
            root_state: Some(RootState {
                permissions: 0o000,
                ..ROOT
            }),
            ..same_as_scan(&scanned)
        };
        let status = PreviewStatus::evaluate(Some((&scanned, 1)), 0, locked, 0);
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.root-permissions-changed"));
        let new_owner = Revalidation {
            root_state: Some(RootState { owner: 0, ..ROOT }),
            ..same_as_scan(&scanned)
        };
        let status = PreviewStatus::evaluate(Some((&scanned, 1)), 0, new_owner, 0);
        assert!(status.has_reason("freshness.root-permissions-changed"));
        let search_denied_by_acl = Revalidation {
            root_state: Some(RootState {
                effective_access: RootState::READ | RootState::WRITE,
                ..ROOT
            }),
            ..same_as_scan(&scanned)
        };
        let status = PreviewStatus::evaluate(Some((&scanned, 1)), 0, search_denied_by_acl, 0);
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.root-permissions-changed"));
        let missing = Revalidation {
            root_state: None,
            ..same_as_scan(&scanned)
        };
        let status = PreviewStatus::evaluate(Some((&scanned, 1)), 0, missing, 0);
        assert!(status.has_reason("freshness.root-unavailable"));
        let mut unreadable = snapshot(&[], vec![CoverageGap::RootUnavailable { code: 13 }]);
        unreadable.root_state = None;
        let readable_now = Revalidation {
            root_state: Some(ROOT),
            processes: ProcessObservation::default(),
        };
        let status = PreviewStatus::evaluate(Some((&unreadable, 1)), 0, readable_now, 0);
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.root-available"));
        let still_unreadable = Revalidation::at_scan(&unreadable);
        let status = PreviewStatus::evaluate(Some((&unreadable, 1)), 0, still_unreadable, 0);
        assert_eq!(status.validity, PreviewValidity::Current);
        assert_eq!(status.coverage, SnapshotCoverage::Partial);
    }

    #[test]
    fn activity_changes_matter_only_for_agent_families_in_the_snapshot() {
        let codex_started = ProcessObservation {
            codex_name_observed: true,
            ..ProcessObservation::default()
        };
        let plain = snapshot(&[FindingKind::PackageOrBuildDirectory], Vec::new());
        let status = PreviewStatus::evaluate(
            Some((&plain, 1)),
            0,
            Revalidation {
                processes: codex_started,
                ..same_as_scan(&plain)
            },
            0,
        );
        assert_eq!(status.validity, PreviewValidity::Current);
        let claude_only = snapshot(&[FindingKind::ClaudeDirectory], Vec::new());
        let status = PreviewStatus::evaluate(
            Some((&claude_only, 1)),
            0,
            Revalidation {
                processes: codex_started,
                ..same_as_scan(&claude_only)
            },
            0,
        );
        assert_eq!(status.validity, PreviewValidity::Current);
        let codex = snapshot(&[FindingKind::CodexDirectory], Vec::new());
        let status = PreviewStatus::evaluate(
            Some((&codex, 1)),
            0,
            Revalidation {
                processes: codex_started,
                ..same_as_scan(&codex)
            },
            0,
        );
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.activity-changed"));
        let copilot = snapshot(&[FindingKind::CopilotDirectory], Vec::new());
        let status = PreviewStatus::evaluate(
            Some((&copilot, 1)),
            0,
            Revalidation {
                processes: ProcessObservation {
                    copilot_name_observed: true,
                    ..ProcessObservation::default()
                },
                ..same_as_scan(&copilot)
            },
            0,
        );
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.activity-changed"));
        let unreadable_table = ProcessObservation {
            failed: true,
            ..ProcessObservation::default()
        };
        let status = PreviewStatus::evaluate(
            Some((&claude_only, 1)),
            0,
            Revalidation {
                processes: unreadable_table,
                ..same_as_scan(&claude_only)
            },
            0,
        );
        assert!(status.has_reason("freshness.activity-changed"));
    }

    #[test]
    fn go_process_exit_outdates_a_scan_taken_while_go_was_running() {
        let mut scanned = snapshot(&[], Vec::new());
        scanned.processes = ProcessObservation {
            go_name_observed: true,
            ..ProcessObservation::default()
        };
        let status = PreviewStatus::evaluate(
            Some((&scanned, 1)),
            0,
            Revalidation {
                processes: ProcessObservation::default(),
                ..same_as_scan(&scanned)
            },
            0,
        );
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.activity-changed"));
        let with_findings = snapshot(&[FindingKind::GoBuildCacheEntry], Vec::new());
        let status = PreviewStatus::evaluate(
            Some((&with_findings, 1)),
            0,
            Revalidation {
                processes: ProcessObservation {
                    go_name_observed: true,
                    ..ProcessObservation::default()
                },
                ..same_as_scan(&with_findings)
            },
            0,
        );
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.activity-changed"));
    }

    #[test]
    fn a_snapshot_from_other_rules_is_outdated() {
        let mut scanned = snapshot(&[], Vec::new());
        scanned.rule_version = "custos.rules.v1".to_owned();
        let status = PreviewStatus::evaluate(Some((&scanned, 1)), 0, same_as_scan(&scanned), 0);
        assert_eq!(status.validity, PreviewValidity::Outdated);
        assert!(status.has_reason("freshness.rules-changed"));
    }
}
