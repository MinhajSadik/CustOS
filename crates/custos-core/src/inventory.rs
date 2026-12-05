use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::coverage::ProcessObservation;
use crate::finding::Reason;
use crate::model::{CatalogEntry, EntryKind, FileIdentity};
use crate::rules::ScratchpadRule;
use crate::text::{fold, proper_ancestors};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentFamily {
    ClaudeCode,
    Codex,
    CopilotCli,
}

impl AgentFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claudeCode",
            Self::Codex => "codex",
            Self::CopilotCli => "copilotCli",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentLayout {
    StateHome,
    ProjectConfiguration,
    Scratchpad,
}

impl AgentLayout {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StateHome => "stateHome",
            Self::ProjectConfiguration => "projectConfiguration",
            Self::Scratchpad => "scratchpad",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ActivityEvidence {
    ProcessNameObserved,
    Unknown,
    VisibilityUnavailable,
}

impl ActivityEvidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProcessNameObserved => "processNameObserved",
            Self::Unknown => "unknown",
            Self::VisibilityUnavailable => "visibilityUnavailable",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentCount {
    pub label: String,
    pub value: u64,
}

impl AgentCount {
    fn new(label: &str, value: u64) -> Self {
        Self {
            label: label.to_owned(),
            value,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentReport {
    pub id: String,
    pub family: AgentFamily,
    pub layout: AgentLayout,
    pub relative_path: String,
    pub version: Option<String>,
    pub activity: ActivityEvidence,
    pub counts: Vec<AgentCount>,
    pub limitations: Vec<String>,
    pub evidence: Vec<Reason>,
}

impl AgentReport {
    pub fn display_path(&self) -> &str {
        if self.relative_path.is_empty() {
            "(granted folder)"
        } else {
            &self.relative_path
        }
    }
}

#[derive(Debug, Clone, Default)]
struct ClaudeBucket {
    project_directories: u64,
    transcripts: u64,
    superseded: u64,
    checkpoints: u64,
    memory_directories: u64,
    has_settings: bool,
    has_history: bool,
    has_credentials: bool,
    has_projects: bool,
}

#[derive(Debug, Clone, Default)]
struct CodexBucket {
    has_config: bool,
    has_auth: bool,
    has_history: bool,
    saw_sessions: bool,
    saw_archived: bool,
    session_jsonl: u64,
    archived_jsonl: u64,
}

#[derive(Debug, Clone, Default)]
struct CopilotBucket {
    has_config: bool,
    has_settings: bool,
    has_session_store: bool,
    saw_session_state: bool,
    session_directories: u64,
    event_logs: u64,
    checkpoint_directories: u64,
}

#[derive(Debug, Clone)]
pub struct AgentReducer {
    claude: HashMap<String, ClaudeBucket>,
    codex: HashMap<String, CodexBucket>,
    copilot: HashMap<String, CopilotBucket>,
    scratchpads: BTreeMap<String, FileIdentity>,
    root_name: String,
}

impl AgentReducer {
    pub fn new(root_name: &str) -> Self {
        let mut reducer = Self {
            claude: HashMap::new(),
            codex: HashMap::new(),
            copilot: HashMap::new(),
            scratchpads: BTreeMap::new(),
            root_name: root_name.to_owned(),
        };
        let folded = fold(root_name);
        if folded == ".claude" {
            reducer.claude.insert(String::new(), ClaudeBucket::default());
        }
        if folded == ".codex" {
            reducer.codex.insert(String::new(), CodexBucket::default());
        }
        if folded == ".copilot" {
            reducer.copilot.insert(String::new(), CopilotBucket::default());
        }
        reducer
    }

    pub fn observe(&mut self, entry: &CatalogEntry) {
        if entry.kind == EntryKind::Directory {
            let folded = fold(&entry.name);
            match folded.as_ref() {
                ".claude" => {
                    self.claude.entry(entry.relative_path.clone()).or_default();
                }
                ".codex" => {
                    self.codex.entry(entry.relative_path.clone()).or_default();
                }
                ".copilot" => {
                    self.copilot.entry(entry.relative_path.clone()).or_default();
                }
                "scratchpad" => {
                    self.scratchpads
                        .insert(entry.relative_path.clone(), entry.identity);
                }
                _ => {}
            }
        }
        if self.claude.is_empty() && self.codex.is_empty() && self.copilot.is_empty() {
            return;
        }
        for prefix in proper_ancestors(&entry.relative_path) {
            let relative = if prefix.is_empty() {
                entry.relative_path.as_str()
            } else {
                &entry.relative_path[prefix.len() + 1..]
            };
            if let Some(bucket) = self.claude.get_mut(prefix) {
                record_claude(bucket, relative, entry);
            }
            if let Some(bucket) = self.codex.get_mut(prefix) {
                record_codex(bucket, relative, entry);
            }
            if let Some(bucket) = self.copilot.get_mut(prefix) {
                record_copilot(bucket, relative, entry);
            }
        }
    }

    pub fn reports(&self, root_path: &str, processes: &ProcessObservation) -> Vec<AgentReport> {
        let mut reports = Vec::new();
        let mut claude: Vec<(&String, &ClaudeBucket)> = self.claude.iter().collect();
        claude.sort_by(|left, right| left.0.cmp(right.0));
        for (prefix, bucket) in claude {
            let layout = if bucket.has_projects || bucket.has_history || bucket.has_credentials {
                AgentLayout::StateHome
            } else {
                AgentLayout::ProjectConfiguration
            };
            reports.push(claude_report(prefix, bucket, layout, processes));
        }
        let mut codex: Vec<(&String, &CodexBucket)> = self.codex.iter().collect();
        codex.sort_by(|left, right| left.0.cmp(right.0));
        for (prefix, bucket) in codex {
            let layout =
                if bucket.has_auth || bucket.has_history || bucket.saw_sessions || bucket.saw_archived {
                    AgentLayout::StateHome
                } else {
                    AgentLayout::ProjectConfiguration
                };
            reports.push(codex_report(prefix, bucket, layout, processes));
        }
        let mut copilot: Vec<(&String, &CopilotBucket)> = self.copilot.iter().collect();
        copilot.sort_by(|left, right| left.0.cmp(right.0));
        for (prefix, bucket) in copilot {
            let layout = if bucket.has_config
                || bucket.has_settings
                || bucket.has_session_store
                || bucket.saw_session_state
            {
                AgentLayout::StateHome
            } else {
                AgentLayout::ProjectConfiguration
            };
            reports.push(copilot_report(prefix, bucket, layout, processes));
        }
        for path in self.scratchpads.keys() {
            let name = path
                .rsplit('/')
                .next()
                .filter(|_| !path.is_empty())
                .unwrap_or(&self.root_name);
            if ScratchpadRule::matches(path, root_path, name, true) {
                reports.push(scratchpad_report(path, processes));
            }
        }
        reports.sort_by(|left, right| {
            left.family
                .as_str()
                .cmp(right.family.as_str())
                .then_with(|| left.relative_path.cmp(&right.relative_path))
        });
        reports
    }
}

fn record_claude(bucket: &mut ClaudeBucket, relative: &str, entry: &CatalogEntry) {
    let parts: Vec<&str> = relative.split('/').filter(|part| !part.is_empty()).collect();
    let is_directory = entry.kind == EntryKind::Directory;
    if parts.len() == 1 && !is_directory {
        match fold(&entry.name).as_ref() {
            "settings.json" | "settings.local.json" => bucket.has_settings = true,
            "history.jsonl" => bucket.has_history = true,
            ".credentials.json" => bucket.has_credentials = true,
            _ => {}
        }
    }
    if parts.len() == 1 && is_directory && entry.name == "projects" {
        bucket.has_projects = true;
    }
    if parts.len() == 2 && parts[0] == "projects" && is_directory {
        bucket.project_directories += 1;
    }
    if parts.len() == 3
        && parts[0] == "projects"
        && entry.kind == EntryKind::Regular
        && fold(&entry.name).ends_with(".jsonl")
    {
        if entry.name.contains(".orphaned") || entry.name.contains(".superseded") {
            bucket.superseded += 1;
        } else {
            bucket.transcripts += 1;
        }
    }
    if parts.len() == 2 && parts[0] == "file-history" && is_directory {
        bucket.checkpoints += 1;
    }
    if parts.len() == 3 && parts[0] == "projects" && entry.name == "memory" && is_directory {
        bucket.memory_directories += 1;
    }
}

fn record_codex(bucket: &mut CodexBucket, relative: &str, entry: &CatalogEntry) {
    let parts: Vec<&str> = relative.split('/').filter(|part| !part.is_empty()).collect();
    let is_directory = entry.kind == EntryKind::Directory;
    if parts.len() == 1 && !is_directory {
        match fold(&entry.name).as_ref() {
            "config.toml" => bucket.has_config = true,
            "auth.json" => bucket.has_auth = true,
            "history.jsonl" => bucket.has_history = true,
            _ => {}
        }
    }
    if parts.len() == 1 && is_directory && entry.name == "sessions" {
        bucket.saw_sessions = true;
    }
    if parts.len() == 1 && is_directory && entry.name == "archived_sessions" {
        bucket.saw_archived = true;
    }
    if entry.kind == EntryKind::Regular && fold(&entry.name).ends_with(".jsonl") {
        match parts.first() {
            Some(&"sessions") => bucket.session_jsonl += 1,
            Some(&"archived_sessions") => bucket.archived_jsonl += 1,
            _ => {}
        }
    }
}

fn record_copilot(bucket: &mut CopilotBucket, relative: &str, entry: &CatalogEntry) {
    let parts: Vec<&str> = relative.split('/').filter(|part| !part.is_empty()).collect();
    let is_directory = entry.kind == EntryKind::Directory;
    if parts.len() == 1 && !is_directory {
        match fold(&entry.name).as_ref() {
            "config.json" => bucket.has_config = true,
            "settings.json" => bucket.has_settings = true,
            "session-store.db" => bucket.has_session_store = true,
            _ => {}
        }
    }
    if parts.len() == 1 && is_directory && fold(&entry.name) == "session-state" {
        bucket.saw_session_state = true;
    }
    if parts.len() == 2 && parts[0] == "session-state" && is_directory {
        bucket.session_directories += 1;
    }
    if parts.len() == 3
        && parts[0] == "session-state"
        && entry.kind == EntryKind::Regular
        && fold(&entry.name) == "events.jsonl"
    {
        bucket.event_logs += 1;
    }
    if parts.len() == 3
        && parts[0] == "session-state"
        && is_directory
        && fold(&entry.name) == "checkpoints"
    {
        bucket.checkpoint_directories += 1;
    }
}

fn activity(observed: bool, failed: bool, limitations: &mut Vec<String>) -> ActivityEvidence {
    if failed {
        limitations.push("Process names could not be read. Activity is unknown.".to_owned());
        return ActivityEvidence::VisibilityUnavailable;
    }
    if observed {
        ActivityEvidence::ProcessNameObserved
    } else {
        ActivityEvidence::Unknown
    }
}

fn claude_report(
    prefix: &str,
    bucket: &ClaudeBucket,
    layout: AgentLayout,
    processes: &ProcessObservation,
) -> AgentReport {
    let mut evidence = vec![Reason::new(
        "agent.claude.layout",
        if layout == AgentLayout::StateHome {
            "The folder matches Claude Code local state. File contents were not read. The tool version was not established."
        } else {
            "The folder matches Claude Code project configuration. It is not treated as the global session store. Contents were not read."
        },
    )];
    if bucket.has_settings {
        evidence.push(Reason::new(
            "agent.claude.settings-present",
            "A settings file is present. It was not opened.",
        ));
    }
    if bucket.has_history {
        evidence.push(Reason::new(
            "agent.claude.history-present",
            "history.jsonl is present. It was not opened.",
        ));
    }
    if bucket.has_credentials {
        evidence.push(Reason::new(
            "agent.claude.credentials-present",
            "A credentials file is present. It was not opened.",
        ));
    }
    let mut limitations = vec![
        "Claude Code's own retention sweep is authoritative for files it manages. Custos does not replace it."
            .to_owned(),
    ];
    let activity = activity(processes.claude_name_observed, processes.failed, &mut limitations);
    if activity == ActivityEvidence::Unknown {
        limitations.push(
            "No process named claude was visible. That does not show these files are unused.".to_owned(),
        );
    }
    AgentReport {
        id: format!("claude|{prefix}"),
        family: AgentFamily::ClaudeCode,
        layout,
        relative_path: prefix.to_owned(),
        version: None,
        activity,
        counts: vec![
            AgentCount::new("Project directories", bucket.project_directories),
            AgentCount::new("Transcript files", bucket.transcripts),
            AgentCount::new("Superseded transcript files", bucket.superseded),
            AgentCount::new("Checkpoint directories", bucket.checkpoints),
            AgentCount::new("Memory directories", bucket.memory_directories),
        ],
        limitations,
        evidence,
    }
}

fn codex_report(
    prefix: &str,
    bucket: &CodexBucket,
    layout: AgentLayout,
    processes: &ProcessObservation,
) -> AgentReport {
    let mut evidence = vec![Reason::new(
        "agent.codex.layout",
        if layout == AgentLayout::StateHome {
            "The folder matches a Codex home (CODEX_HOME, normally ~/.codex). config.toml, auth.json, and history.jsonl were identified by name and not opened."
        } else {
            "The folder matches Codex project configuration. It is not treated as the user state home. Contents were not read."
        },
    )];
    if bucket.saw_sessions || bucket.saw_archived {
        evidence.push(Reason::new(
            "agent.codex.session-directory-unconfirmed",
            "A sessions or archived_sessions directory is present. The current Codex config reference does not document that layout. Names were counted and contents were not read.",
        ));
    }
    let mut limitations = vec![
        "Codex session ownership is not established from a directory listing. Archived, resumed, and forked threads are not distinguished."
            .to_owned(),
    ];
    let activity = activity(processes.codex_name_observed, processes.failed, &mut limitations);
    if activity == ActivityEvidence::Unknown {
        limitations.push(
            "No process named codex was visible. That does not show these files are unused.".to_owned(),
        );
    }
    AgentReport {
        id: format!("codex|{prefix}"),
        family: AgentFamily::Codex,
        layout,
        relative_path: prefix.to_owned(),
        version: None,
        activity,
        counts: vec![
            AgentCount::new("JSONL files under sessions", bucket.session_jsonl),
            AgentCount::new("JSONL files under archived_sessions", bucket.archived_jsonl),
        ],
        limitations,
        evidence,
    }
}

fn copilot_report(
    prefix: &str,
    bucket: &CopilotBucket,
    layout: AgentLayout,
    processes: &ProcessObservation,
) -> AgentReport {
    let mut evidence = vec![Reason::new(
        "agent.copilot.layout",
        if layout == AgentLayout::StateHome {
            "The folder matches a GitHub Copilot CLI home (COPILOT_HOME, normally ~/.copilot). Documented names such as config.json, settings.json, session-store.db, and session-state were identified by name and not opened."
        } else {
            "The folder is named .copilot. It is treated as Copilot CLI configuration without confirmed state-home markers. Contents were not read."
        },
    )];
    if bucket.saw_session_state {
        evidence.push(Reason::new(
            "agent.copilot.session-state-present",
            "A session-state directory is present. Session IDs under it were counted by directory name. Contents were not read.",
        ));
    }
    if bucket.has_config {
        evidence.push(Reason::new(
            "agent.copilot.config-present",
            "config.json is present. It was not opened.",
        ));
    }
    if bucket.has_settings {
        evidence.push(Reason::new(
            "agent.copilot.settings-present",
            "settings.json is present. It was not opened.",
        ));
    }
    if bucket.has_session_store {
        evidence.push(Reason::new(
            "agent.copilot.session-store-present",
            "session-store.db is present by name. It was not opened.",
        ));
    }
    let mut limitations = vec![
        "A Copilot CLI layout finding does not extend to the editor extension or a cloud agent. Session resume ownership is not established from directory names."
            .to_owned(),
    ];
    let activity = activity(
        processes.copilot_name_observed,
        processes.failed,
        &mut limitations,
    );
    if activity == ActivityEvidence::Unknown {
        limitations.push(
            "No process named copilot was visible. That does not show these files are unused."
                .to_owned(),
        );
    }
    AgentReport {
        id: format!("copilot|{prefix}"),
        family: AgentFamily::CopilotCli,
        layout,
        relative_path: prefix.to_owned(),
        version: None,
        activity,
        counts: vec![
            AgentCount::new("Session directories", bucket.session_directories),
            AgentCount::new("Session event logs", bucket.event_logs),
            AgentCount::new("Checkpoint directories", bucket.checkpoint_directories),
        ],
        limitations,
        evidence,
    }
}

fn scratchpad_report(path: &str, processes: &ProcessObservation) -> AgentReport {
    let mut limitations = vec![
        "A matching path can still hold the only copy of a draft. The operating system may also delete temp files on its own."
            .to_owned(),
    ];
    let activity = activity(processes.claude_name_observed, processes.failed, &mut limitations);
    AgentReport {
        id: format!("scratchpad|{path}"),
        family: AgentFamily::ClaudeCode,
        layout: AgentLayout::Scratchpad,
        relative_path: path.to_owned(),
        version: None,
        activity,
        counts: Vec::new(),
        limitations,
        evidence: vec![Reason::new(
            "agent.claude.scratchpad-path",
            "The path matches the documented macOS scratchpad shape under a claude-<user id> temp directory. Contents were not read and are not disposable.",
        )],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, kind: EntryKind) -> CatalogEntry {
        CatalogEntry {
            sharing: crate::model::BlockSharing::default(),
            relative_path: path.to_owned(),
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            identity: FileIdentity {
                device: 1,
                inode: path.len() as u64,
            },
            kind,
            logical_bytes: 0,
            allocated_bytes: Some(0),
            link_count: 1,
            modified_at: None,
            changed_at: None,
            depth: 1,
        }
    }

    #[test]
    fn root_named_claude_is_its_own_bucket() {
        let mut reducer = AgentReducer::new(".claude");
        reducer.observe(&entry("projects", EntryKind::Directory));
        reducer.observe(&entry("projects/p", EntryKind::Directory));
        reducer.observe(&entry("projects/p/s.jsonl", EntryKind::Regular));
        let reports = reducer.reports("/home/.claude", &ProcessObservation::default());
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].layout, AgentLayout::StateHome);
        assert_eq!(reports[0].relative_path, "");
        assert_eq!(reports[0].counts[0].value, 1);
        assert_eq!(reports[0].counts[1].value, 1);
        assert_eq!(reports[0].activity, ActivityEvidence::Unknown);
    }

    #[test]
    fn project_configuration_without_state_markers() {
        let mut reducer = AgentReducer::new("repo");
        reducer.observe(&entry(".claude", EntryKind::Directory));
        reducer.observe(&entry(".claude/settings.json", EntryKind::Regular));
        let reports = reducer.reports(
            "/repo",
            &ProcessObservation {
                failed: true,
                ..ProcessObservation::default()
            },
        );
        assert_eq!(reports[0].layout, AgentLayout::ProjectConfiguration);
        assert_eq!(reports[0].activity, ActivityEvidence::VisibilityUnavailable);
        assert!(
            reports[0]
                .evidence
                .iter()
                .any(|reason| reason.code == "agent.claude.settings-present")
        );
    }

    #[test]
    fn nested_buckets_both_count_shared_descendants() {
        let mut reducer = AgentReducer::new("root");
        reducer.observe(&entry(".codex", EntryKind::Directory));
        reducer.observe(&entry(".codex/x", EntryKind::Directory));
        reducer.observe(&entry(".codex/x/.codex", EntryKind::Directory));
        reducer.observe(&entry(".codex/x/.codex/sessions", EntryKind::Directory));
        reducer.observe(&entry(".codex/x/.codex/sessions/a.jsonl", EntryKind::Regular));
        let reports = reducer.reports("/root", &ProcessObservation::default());
        assert_eq!(reports.len(), 2);
        assert_eq!(reports[0].counts[0].value, 0);
        assert_eq!(reports[1].layout, AgentLayout::StateHome);
        assert_eq!(reports[1].counts[0].value, 1);
    }

    #[test]
    fn copilot_state_home_counts_session_layout_by_name() {
        let mut reducer = AgentReducer::new("root");
        reducer.observe(&entry(".copilot", EntryKind::Directory));
        reducer.observe(&entry(".copilot/config.json", EntryKind::Regular));
        reducer.observe(&entry(".copilot/settings.json", EntryKind::Regular));
        reducer.observe(&entry(".copilot/session-store.db", EntryKind::Regular));
        reducer.observe(&entry(".copilot/session-state", EntryKind::Directory));
        reducer.observe(&entry(
            ".copilot/session-state/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            EntryKind::Directory,
        ));
        reducer.observe(&entry(
            ".copilot/session-state/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee/events.jsonl",
            EntryKind::Regular,
        ));
        reducer.observe(&entry(
            ".copilot/session-state/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee/checkpoints",
            EntryKind::Directory,
        ));
        let reports = reducer.reports("/root", &ProcessObservation::default());
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].family, AgentFamily::CopilotCli);
        assert_eq!(reports[0].layout, AgentLayout::StateHome);
        assert_eq!(reports[0].counts[0].value, 1);
        assert_eq!(reports[0].counts[1].value, 1);
        assert_eq!(reports[0].counts[2].value, 1);
        assert!(
            reports[0]
                .evidence
                .iter()
                .any(|reason| reason.code == "agent.copilot.session-state-present")
        );
    }
}
