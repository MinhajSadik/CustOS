#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use custos_core::{
    AgentReducer, CatalogEntry, CleanupPlan, EntryKind, FileIdentity, FindingReducer, PlanExclusions,
    PreviewStatus, ProcessObservation, Revalidation,
};

fn synthetic_entries(projects: u64) -> Vec<CatalogEntry> {
    let mut entries = Vec::new();
    let mut inode = 1;
    let mut push = |path: String, kind: EntryKind| {
        inode += 1;
        let name = path.rsplit('/').next().unwrap_or("").to_owned();
        let depth = path.matches('/').count() as u32 + 1;
        entries.push(CatalogEntry {
            sharing: custos_core::BlockSharing::default(),
            relative_path: path,
            name,
            identity: FileIdentity { device: 1, inode },
            kind,
            logical_bytes: if kind == EntryKind::Regular { 64 } else { 0 },
            allocated_bytes: if kind == EntryKind::Regular {
                Some(4096)
            } else {
                None
            },
            link_count: 1,
            modified_at: Some(1_600_000_000),
            changed_at: Some(1_600_000_000),
            depth,
        });
    };
    for project in 0..projects {
        let base = format!("workspace/project-{project}");
        push(base.clone(), EntryKind::Directory);
        push(format!("{base}/.env"), EntryKind::Regular);
        push(format!("{base}/node_modules"), EntryKind::Directory);
        for package in 0..25 {
            push(format!("{base}/node_modules/p{package}"), EntryKind::Directory);
            for file in 0..18 {
                push(
                    format!("{base}/node_modules/p{package}/f{file}.js"),
                    EntryKind::Regular,
                );
            }
        }
        push(format!("{base}/src"), EntryKind::Directory);
        for file in 0..400 {
            push(format!("{base}/src/file-{file}.rs"), EntryKind::Regular);
        }
    }
    entries
}

fn reducers(criterion: &mut Criterion) {
    let entries = synthetic_entries(100);
    let preview = PreviewStatus::evaluate(
        None,
        0,
        Revalidation {
            root_state: None,
            processes: ProcessObservation::default(),
        },
        0,
    );
    criterion.bench_function("finding_and_agent_reducers_88k_entries", |bench| {
        bench.iter(|| {
            let mut findings = FindingReducer::new("/bench");
            let mut agents = AgentReducer::new("bench");
            for entry in &entries {
                findings.observe(entry);
                agents.observe(entry);
            }
            let findings = findings.into_findings();
            let plan = CleanupPlan::make(
                &findings,
                &PlanExclusions::paths(["workspace/project-1"]),
                preview.clone(),
            );
            black_box((
                plan.findings.len(),
                agents.reports("/bench", &ProcessObservation::default()).len(),
            ))
        });
    });
}

criterion_group!(benches, reducers);
criterion_main!(benches);
