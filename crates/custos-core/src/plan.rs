use serde::Serialize;

use crate::contract::RULE_VERSION;
use crate::finding::{Finding, LifecycleState, PlannedAction, Reason};
use crate::model::PathScope;
use crate::reducer::sort_findings;

pub const PLAN_STATEMENT: &str = "No cleanup action is available. Custos has not qualified a disposable resource class or a safe move and restore. This preview does not change files.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPlan {
    pub rule_version: String,
    pub findings: Vec<Finding>,
    pub excluded_count: u64,
    pub executable_count: u64,
    pub potentially_reclaimable_bytes: Option<i64>,
    pub statement: String,
}

impl CleanupPlan {
    pub fn make<P: AsRef<str>>(findings: &[Finding], excluded_paths: &[P]) -> Self {
        let mut ordered = findings.to_vec();
        sort_findings(&mut ordered);
        let mut kept = Vec::with_capacity(ordered.len());
        let mut excluded = 0;
        for finding in ordered {
            if excluded_paths
                .iter()
                .any(|prefix| PathScope::covers(&finding.relative_path, prefix.as_ref()))
            {
                excluded += 1;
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
            excluded_count: excluded,
            executable_count,
            potentially_reclaimable_bytes: None,
            statement: PLAN_STATEMENT.to_owned(),
        }
    }

    pub fn blocked(mut finding: Finding) -> Finding {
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
    use crate::finding::FindingKind;
    use crate::model::FileIdentity;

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

    #[test]
    fn plan_never_enables_mutation_and_honors_exclusions() {
        let findings = vec![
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
        ];
        let plan = CleanupPlan::make(&findings, &["node_modules"]);
        assert_eq!(plan.executable_count, 0);
        assert_eq!(plan.potentially_reclaimable_bytes, None);
        assert_eq!(plan.excluded_count, 2);
        let paths: Vec<&str> = plan
            .findings
            .iter()
            .map(|finding| finding.relative_path.as_str())
            .collect();
        assert_eq!(paths, vec![".env", "temp/out"]);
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
        assert!(plan.statement.contains("does not change files"));
    }

    #[test]
    fn root_exclusion_uses_dot_and_empty_prefix_hides_everything_else() {
        let findings = vec![
            finding("", FindingKind::ClaudeDirectory, LifecycleState::Retained, 1),
            finding("a", FindingKind::CredentialFile, LifecycleState::Retained, 2),
        ];
        let root_only = CleanupPlan::make(&findings, &["."]);
        assert_eq!(root_only.excluded_count, 1);
        assert_eq!(root_only.findings[0].relative_path, "a");
        let children = CleanupPlan::make(&findings, &[""]);
        assert_eq!(children.excluded_count, 1);
        assert_eq!(children.findings[0].relative_path, "");
    }

    #[test]
    fn serialized_plan_reports_null_reclaimable_bytes() {
        let plan = CleanupPlan::make::<&str>(&[], &[]);
        let value = serde_json::to_value(&plan).expect("serialize");
        assert!(value["potentiallyReclaimableBytes"].is_null());
        assert_eq!(value["executableCount"], 0);
    }
}
