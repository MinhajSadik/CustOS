use serde::Serialize;

use crate::contract::{MUTATION_ENABLED, RULE_VERSION};
use crate::finding::{Finding, FindingKind, LifecycleState, PlannedAction, Reason};
use crate::model::PathScope;
use crate::preview::PreviewStatus;
use crate::reducer::sort_findings;

pub const PLAN_STATEMENT: &str = "Go build-cache trim entries and Homebrew download-cache age-prune entries can be moved into recoverable same-volume custody through the Mac window, session, CLI, or C ABI. A move does not free space. Purge is not available. Other classes stay non-executable.";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanExclusions<'a> {
    pub paths: Vec<&'a str>,
    pub kinds: Vec<FindingKind>,
}

impl<'a> PlanExclusions<'a> {
    pub fn paths(paths: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            paths: paths.into_iter().collect(),
            kinds: Vec::new(),
        }
    }

    fn by_path(&self, finding: &Finding) -> bool {
        self.paths
            .iter()
            .any(|prefix| PathScope::covers(&finding.relative_path, prefix))
    }

    fn by_class(&self, finding: &Finding) -> bool {
        self.kinds.contains(&finding.kind)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPlan {
    pub rule_version: String,
    pub findings: Vec<Finding>,
    pub excluded_count: u64,
    pub excluded_by_path: u64,
    pub excluded_by_class: u64,
    pub executable_count: u64,
    pub potentially_reclaimable_bytes: Option<i64>,
    pub statement: String,
    pub preview: PreviewStatus,
}

impl CleanupPlan {
    pub fn make(findings: &[Finding], exclusions: &PlanExclusions<'_>, preview: PreviewStatus) -> Self {
        let mut ordered = findings.to_vec();
        sort_findings(&mut ordered);
        let mut kept = Vec::with_capacity(ordered.len());
        let mut by_path = 0;
        let mut by_class = 0;
        for finding in ordered {
            if exclusions.by_path(&finding) {
                by_path += 1;
                continue;
            }
            if exclusions.by_class(&finding) {
                by_class += 1;
                continue;
            }
            kept.push(Self::blocked(finding));
        }
        let executable_count = kept
            .iter()
            .filter(|finding| finding.action.is_executable())
            .count() as u64;
        Self {
            rule_version: RULE_VERSION.to_owned(),
            findings: kept,
            excluded_count: by_path + by_class,
            excluded_by_path: by_path,
            excluded_by_class: by_class,
            executable_count,
            potentially_reclaimable_bytes: None,
            statement: PLAN_STATEMENT.to_owned(),
            preview,
        }
    }

    pub fn blocked(mut finding: Finding) -> Finding {
        if MUTATION_ENABLED
            && matches!(
                finding.kind,
                FindingKind::GoBuildCacheEntry | FindingKind::HomebrewCachePruneEntry
            )
            && finding.state == LifecycleState::VerifiedDisposable
        {
            finding.action = PlannedAction::move_to_custody();
            return finding;
        }
        if finding.state == LifecycleState::VerifiedDisposable {
            finding.state = LifecycleState::ReviewRequired;
            finding.reasons.push(Reason::new(
                "downgraded.disposable-not-qualified",
                "A disposable label is not enabled. No resource class has passed attribution, mutation, and recovery qualification.",
            ));
        }
        finding.action = PlannedAction::mutation_not_qualified();
        finding
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::ProcessObservation;
    use crate::model::FileIdentity;
    use crate::preview::Revalidation;

    fn finding(path: &str, kind: FindingKind, state: LifecycleState, inode: u64) -> Finding {
        Finding {
            id: path.to_owned(),
            relative_path: path.to_owned(),
            kind,
            state,
            reasons: vec![Reason::new("test", "test")],
            item_count: 1,
            named_logical_bytes: 10,
            named_allocated_bytes: 10,
            allocation_complete: true,
            shared_link: false,
            action: PlannedAction::mutation_not_qualified(),
            identity: FileIdentity { device: 1, inode },
            rule_version: RULE_VERSION.to_owned(),
        }
    }

    fn no_scan() -> PreviewStatus {
        PreviewStatus::evaluate(
            None,
            0,
            Revalidation {
                root_state: None,
                processes: ProcessObservation::default(),
            },
            0,
        )
    }

    fn make(findings: &[Finding], exclusions: &PlanExclusions<'_>) -> CleanupPlan {
        CleanupPlan::make(findings, exclusions, no_scan())
    }

    fn paths(plan: &CleanupPlan) -> Vec<&str> {
        plan.findings
            .iter()
            .map(|finding| finding.relative_path.as_str())
            .collect()
    }

    fn sample() -> Vec<Finding> {
        vec![
            finding(
                "temp/out",
                FindingKind::PackageOrBuildDirectory,
                LifecycleState::VerifiedDisposable,
                1,
            ),
            finding(
                "node_modules",
                FindingKind::PackageOrBuildDirectory,
                LifecycleState::ReviewRequired,
                2,
            ),
            finding(
                "node_modules/.env",
                FindingKind::CredentialFile,
                LifecycleState::Retained,
                3,
            ),
            finding(".env", FindingKind::CredentialFile, LifecycleState::Retained, 4),
            finding(
                ".git",
                FindingKind::SourceControlDirectory,
                LifecycleState::Retained,
                5,
            ),
        ]
    }

    #[test]
    fn plan_never_enables_mutation_and_honors_exclusions() {
        let plan = make(&sample(), &PlanExclusions::paths(["node_modules"]));
        assert_eq!(plan.executable_count, 0);
        assert_eq!(plan.potentially_reclaimable_bytes, None);
        assert_eq!(plan.excluded_count, 2);
        assert_eq!(plan.excluded_by_path, 2);
        assert_eq!(plan.excluded_by_class, 0);
        assert_eq!(paths(&plan), vec![".env", ".git", "temp/out"]);
        let downgraded = plan
            .findings
            .iter()
            .find(|finding| finding.relative_path == "temp/out");
        assert_eq!(
            downgraded.map(|finding| finding.state),
            Some(LifecycleState::ReviewRequired)
        );
        assert!(
            plan.findings
                .iter()
                .all(|finding| !finding.action.is_executable())
        );
        assert!(plan.statement.contains("Purge is not available"));
        assert!(!plan.preview.execution_eligible);
    }

    #[test]
    fn go_build_cache_entries_stay_executable_when_mutation_is_enabled() {
        let findings = vec![finding(
            "ab/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-a",
            FindingKind::GoBuildCacheEntry,
            LifecycleState::VerifiedDisposable,
            42,
        )];
        let plan = make(&findings, &PlanExclusions::default());
        assert_eq!(plan.executable_count, 1);
        assert_eq!(plan.potentially_reclaimable_bytes, None);
        assert_eq!(plan.findings[0].state, LifecycleState::VerifiedDisposable);
        assert!(plan.findings[0].action.is_executable());
        assert!(!plan.preview.execution_eligible);
    }

    #[test]
    fn homebrew_prune_entries_stay_executable_when_mutation_is_enabled() {
        let findings = vec![finding(
            "Library/Caches/Homebrew/wget--1.21.4",
            FindingKind::HomebrewCachePruneEntry,
            LifecycleState::VerifiedDisposable,
            77,
        )];
        let plan = make(&findings, &PlanExclusions::default());
        assert_eq!(plan.executable_count, 1);
        assert_eq!(plan.potentially_reclaimable_bytes, None);
        assert_eq!(plan.findings[0].state, LifecycleState::VerifiedDisposable);
        assert!(plan.findings[0].action.is_executable());
        assert!(!plan.preview.execution_eligible);
        assert!(plan.statement.contains("Homebrew"));
    }

    #[test]
    fn root_exclusion_uses_dot_and_empty_prefix_hides_everything_else() {
        let findings = vec![
            finding("", FindingKind::ClaudeDirectory, LifecycleState::Retained, 1),
            finding("a", FindingKind::CredentialFile, LifecycleState::Retained, 2),
        ];
        let root_only = make(&findings, &PlanExclusions::paths(["."]));
        assert_eq!(root_only.excluded_count, 1);
        assert_eq!(root_only.findings[0].relative_path, "a");
        let children = make(&findings, &PlanExclusions::paths([""]));
        assert_eq!(children.excluded_count, 1);
        assert_eq!(children.findings[0].relative_path, "");
    }

    #[test]
    fn class_exclusion_hides_only_matching_kinds_and_paths_win_over_classes() {
        let findings = sample();
        let by_class = make(
            &findings,
            &PlanExclusions {
                paths: Vec::new(),
                kinds: vec![FindingKind::CredentialFile],
            },
        );
        assert_eq!(by_class.excluded_by_class, 2);
        assert_eq!(by_class.excluded_by_path, 0);
        assert_eq!(paths(&by_class), vec![".git", "node_modules", "temp/out"]);
        let combined = make(
            &findings,
            &PlanExclusions {
                paths: vec!["node_modules"],
                kinds: vec![FindingKind::CredentialFile, FindingKind::PackageOrBuildDirectory],
            },
        );
        assert_eq!(combined.excluded_by_path, 2);
        assert_eq!(combined.excluded_by_class, 2);
        assert_eq!(combined.excluded_count, 4);
        assert_eq!(paths(&combined), vec![".git"]);
        assert_eq!(
            combined.excluded_count + combined.findings.len() as u64,
            findings.len() as u64
        );
    }

    #[test]
    fn exclusions_only_remove_findings_and_never_change_the_ones_kept() {
        let findings = sample();
        let unfiltered = make(&findings, &PlanExclusions::default());
        let every_combination = [
            PlanExclusions::default(),
            PlanExclusions::paths(["node_modules"]),
            PlanExclusions {
                paths: Vec::new(),
                kinds: vec![FindingKind::PackageOrBuildDirectory],
            },
            PlanExclusions {
                paths: vec!["."],
                kinds: FindingKind::ALL.to_vec(),
            },
        ];
        for exclusions in &every_combination {
            let plan = make(&findings, exclusions);
            for kept in &plan.findings {
                let original = unfiltered
                    .findings
                    .iter()
                    .find(|finding| finding.id == kept.id)
                    .expect("kept finding was in the unfiltered plan");
                assert_eq!(kept, original);
                assert!(!kept.action.is_executable());
            }
            assert_eq!(plan.executable_count, 0);
            assert_eq!(plan.potentially_reclaimable_bytes, None);
        }
        let everything = make(&findings, &every_combination[3]);
        assert!(everything.findings.is_empty());
        assert_eq!(everything.excluded_count, findings.len() as u64);
        let protected_kept = unfiltered
            .findings
            .iter()
            .filter(|finding| finding.state == LifecycleState::Retained)
            .count();
        assert_eq!(protected_kept, 3);
    }

    #[test]
    fn serialized_plan_reports_null_reclaimable_bytes_and_preview_status() {
        let plan = make(&[], &PlanExclusions::default());
        let value = serde_json::to_value(&plan).expect("serialize");
        assert!(value["potentiallyReclaimableBytes"].is_null());
        assert_eq!(value["executableCount"], 0);
        assert_eq!(value["excludedByClass"], 0);
        assert_eq!(value["preview"]["validity"], "noScan");
        assert_eq!(value["preview"]["executionEligible"], false);
    }
}
