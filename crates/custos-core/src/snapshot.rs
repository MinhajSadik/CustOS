use serde::Serialize;

use crate::coverage::{CoverageGap, CoverageNote, HostFacts, ProcessObservation, VolumeReading};
use crate::finding::Finding;
use crate::inventory::AgentReport;
use crate::model::{RootState, StorageTotals};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSnapshot {
    pub root_path: String,
    pub scanned_at_ms: i64,
    pub totals: StorageTotals,
    pub findings: Vec<Finding>,
    pub agents: Vec<AgentReport>,
    pub gaps: Vec<CoverageGap>,
    pub notes: Vec<CoverageNote>,
    pub visited_entries: u64,
    pub peak_directory_workers: u32,
    pub rule_version: String,
    pub volume: VolumeReading,
    pub host: HostFacts,
    pub root_state: Option<RootState>,
    pub processes: ProcessObservation,
}

impl ScanSnapshot {
    pub fn is_complete(&self) -> bool {
        self.gaps.is_empty()
    }

    pub fn was_cancelled(&self) -> bool {
        self.gaps.contains(&CoverageGap::Cancelled)
    }

    pub fn executable_findings(&self) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.action.is_executable())
            .count()
    }

    pub fn textual_summary(&self) -> String {
        let mut lines: Vec<String> = vec![self.root_path.clone(), self.rule_version.clone()];
        lines.extend(self.gaps.iter().map(CoverageGap::explanation));
        lines.extend(self.notes.iter().map(CoverageNote::explanation));
        for finding in &self.findings {
            lines.push(finding.display_path().to_owned());
            lines.push(finding.kind.as_str().to_owned());
            lines.push(finding.state.as_str().to_owned());
            lines.extend(
                finding
                    .reasons
                    .iter()
                    .map(|reason| format!("{} {}", reason.code, reason.detail)),
            );
            lines.push(finding.action.explanation().to_owned());
        }
        for agent in &self.agents {
            lines.push(agent.display_path().to_owned());
            lines.push(agent.family.as_str().to_owned());
            lines.push(agent.layout.as_str().to_owned());
            lines.push(agent.activity.as_str().to_owned());
            lines.extend(
                agent
                    .evidence
                    .iter()
                    .map(|reason| format!("{} {}", reason.code, reason.detail)),
            );
            lines.extend(agent.limitations.iter().cloned());
            lines.extend(
                agent
                    .counts
                    .iter()
                    .map(|count| format!("{} {}", count.label, count.value)),
            );
        }
        lines.join("\n")
    }
}
