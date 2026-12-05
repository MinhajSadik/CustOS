#![no_main]

use custos_core::{
    AgentReducer, CatalogEntry, CleanupPlan, EntryKind, FileIdentity, FindingKind, FindingReducer, LifecycleState,
    PlanExclusions, PreviewStatus, ProcessObservation, Revalidation, TotalsAccumulator,
};
use libfuzzer_sys::fuzz_target;

const NAMES: [&str; 36] = [
    ".git", "node_modules", ".env", ".claude", ".codex", ".copilot", "projects", "session.jsonl",
    "x.orphaned.jsonl", "scratchpad", "claude-501", "memory", "sessions", "archived_sessions",
    "file-history", "auth.json", "history.jsonl", "cache.sqlite", "DerivedData", "src", "Ünïcødé",
    "Library", "CloudStorage", "Mobile Documents", ".dropbox", ".dropbox.cache", ".ODContainer-OneDrive",
    "2011-07-03-123456.backup", "a.bak", "session-state", "events.jsonl", "checkpoints", ".turbo",
    ".pytest_cache", ".venv", "venv",
];

fuzz_target!(|data: &[u8]| {
    let root = if data.first().copied().unwrap_or(0) % 3 == 0 { ".claude" } else { "root" };
    let mut directories: Vec<String> = vec![String::new()];
    let mut findings = FindingReducer::new("/private/tmp");
    let mut agents = AgentReducer::new(root);
    let mut totals = TotalsAccumulator::new();
    let root_entry = CatalogEntry {
        sharing: custos_core::BlockSharing::default(),
        relative_path: String::new(),
        name: root.to_owned(),
        identity: FileIdentity { device: 1, inode: 1 },
        kind: EntryKind::Directory,
        logical_bytes: 0,
        allocated_bytes: None,
        link_count: 1,
        modified_at: None,
        changed_at: None,
        depth: 0,
    };
    findings.observe(&root_entry);
    agents.observe(&root_entry);
    totals.include(&root_entry);
    for (index, chunk) in data.chunks_exact(4).enumerate().take(2_000) {
        let parent = directories[usize::from(chunk[0]) % directories.len()].clone();
        let name = NAMES[usize::from(chunk[1]) % NAMES.len()];
        let kind = match chunk[2] % 4 {
            0 => EntryKind::Directory,
            1 => EntryKind::Regular,
            2 => EntryKind::Symlink,
            _ => EntryKind::Other,
        };
        let relative_path = if parent.is_empty() { name.to_owned() } else { format!("{parent}/{name}") };
        if directories.contains(&relative_path) {
            continue;
        }
        let inode = if chunk[3] % 7 == 0 { 2 } else { index as u64 + 3 };
        let entry = CatalogEntry {
            sharing: custos_core::BlockSharing::default(),
            relative_path: relative_path.clone(),
            name: name.to_owned(),
            identity: FileIdentity { device: 1, inode },
            kind,
            logical_bytes: i64::from(chunk[3]) * 1_000_000_000_000,
            allocated_bytes: if chunk[3] % 5 == 0 { None } else { Some(i64::from(chunk[3]) * 4096) },
            link_count: u64::from(chunk[3] % 3) + 1,
            modified_at: Some(i64::from(chunk[3])),
            changed_at: Some(i64::from(chunk[3])),
            depth: relative_path.matches('/').count() as u32 + 1,
        };
        findings.observe(&entry);
        agents.observe(&entry);
        totals.include(&entry);
        if kind == EntryKind::Directory {
            directories.push(relative_path);
        }
    }
    let processes = ProcessObservation {
        claude_name_observed: data.len() % 2 == 0,
        codex_name_observed: data.len() % 3 == 0,
        copilot_name_observed: data.len() % 11 == 0,
        go_name_observed: data.len() % 7 == 0,
        failed: data.len() % 5 == 0,
    };
    let mut findings = findings.into_findings();
    custos_core::apply_activity(&mut findings, &processes);
    let _ = agents.reports("/private/tmp", &processes);
    let totals = totals.finish();
    assert!(totals.unique_logical_bytes <= totals.named_logical_bytes);
    assert!(totals.unique_regular_files <= totals.regular_names);
    let selector = data.last().copied().unwrap_or(0);
    let exclusions = PlanExclusions {
        paths: directories.iter().take(3).map(String::as_str).collect(),
        kinds: FindingKind::ALL
            .into_iter()
            .enumerate()
            .filter(|(index, _)| selector & (1 << (index % 8)) != 0)
            .map(|(_, kind)| kind)
            .collect(),
    };
    let preview = PreviewStatus::evaluate(
        None,
        0,
        Revalidation {
            root_state: None,
            processes,
        },
        0,
    );
    let plan = CleanupPlan::make(&findings, &exclusions, preview);
    assert_eq!(plan.excluded_by_path + plan.excluded_by_class, plan.excluded_count);
    assert!(plan.findings.iter().all(|finding| !exclusions.kinds.contains(&finding.kind)));
    assert!(!plan.preview.execution_eligible);
    assert_eq!(plan.potentially_reclaimable_bytes, None);
    assert_eq!(
        plan.executable_count,
        plan.findings
            .iter()
            .filter(|finding| finding.action.is_executable())
            .count() as u64
    );
    assert!(plan.findings.iter().all(|finding| {
        if matches!(
            finding.kind,
            FindingKind::GoBuildCacheEntry | FindingKind::HomebrewCachePruneEntry
        ) && finding.state == LifecycleState::VerifiedDisposable
        {
            finding.action.is_executable()
        } else {
            !finding.action.is_executable() && finding.state != LifecycleState::VerifiedDisposable
        }
    }));
    assert_eq!(plan.findings.len() as u64 + plan.excluded_count, findings.len() as u64);
});
