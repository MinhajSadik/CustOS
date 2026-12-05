use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use custos_core::{
    CleanupPlan, CoverageGap, DEFAULT_SCAN_DEPTH, FindingKind, MAXIMUM_CATALOG_ENTRIES,
    MAXIMUM_DIRECTORY_WORKERS, PlanExclusions, PreviewStatus, PreviewValidity, Revalidation, ScanBudget,
    ScanSnapshot, SnapshotCoverage,
};
use custos_scan::{CancelToken, ScanPlatform, scan};
use custos_session::{BuildInfo, Session};
use serde_json::json;

#[derive(Debug, Parser)]
#[command(
    name = "custos",
    version,
    about = "Custos inventory and gated Go build-cache custody. Metadata-only scans; never reads file contents; purge stays off."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Info {
        #[arg(long)]
        json: bool,
    },
    Scan {
        path: String,
        #[arg(long)]
        json: bool,
        #[arg(long, default_value_t = MAXIMUM_CATALOG_ENTRIES)]
        max_entries: usize,
        #[arg(long, default_value_t = DEFAULT_SCAN_DEPTH)]
        max_depth: u32,
        #[arg(long, default_value_t = MAXIMUM_DIRECTORY_WORKERS)]
        workers: usize,
        #[arg(long = "exclude", value_name = "RELATIVE_PATH")]
        exclude: Vec<String>,
        #[arg(long = "exclude-class", value_name = "FINDING_KIND", value_parser = parse_kind)]
        exclude_class: Vec<FindingKind>,
    },
    Move {
        #[arg(long, value_name = "STATE_DIR")]
        state_dir: String,
        #[arg(long)]
        grant: i64,
        #[arg(long = "finding", value_name = "FINDING_ID")]
        finding: String,
        #[arg(long)]
        json: bool,
    },
    Restore {
        #[arg(long, value_name = "STATE_DIR")]
        state_dir: String,
        #[arg(long = "item", value_name = "CUSTODY_ITEM_ID")]
        item: i64,
        #[arg(long)]
        json: bool,
    },
    Custody {
        #[arg(long, value_name = "STATE_DIR")]
        state_dir: String,
        #[arg(long)]
        json: bool,
    },
}

fn parse_kind(identifier: &str) -> Result<FindingKind, String> {
    FindingKind::from_identifier(identifier).ok_or_else(|| {
        let known: Vec<&str> = FindingKind::ALL.iter().map(|kind| kind.as_str()).collect();
        format!("unknown finding class; expected one of: {}", known.join(", "))
    })
}

fn freshness(preview: &PreviewStatus) -> &'static str {
    match (preview.validity, preview.coverage) {
        (PreviewValidity::NoScan, _) | (_, SnapshotCoverage::None) => "no scan",
        (PreviewValidity::Outdated, _) => "outdated; scan again before relying on it",
        (PreviewValidity::Current, SnapshotCoverage::Partial) => {
            "partial; matches this scan, which did not cover everything"
        }
        (PreviewValidity::Current, SnapshotCoverage::Complete) => "matches this scan",
    }
}

fn bytes(value: i64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut amount = value as f64;
    let mut unit = 0;
    while amount.abs() >= 1024.0 && unit + 1 < UNITS.len() {
        amount /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{value} B")
    } else {
        format!("{amount:.1} {}", UNITS[unit])
    }
}

fn print_summary(snapshot: &ScanSnapshot, plan: &CleanupPlan) {
    println!("Folder: {}", snapshot.root_path);
    println!("Rule set: {}", snapshot.rule_version);
    if snapshot.is_complete() {
        println!("Coverage: complete for the granted folder, within the scan limits.");
    } else {
        println!("Coverage: partial. Decisions below depend only on what was visited.");
    }
    println!("Visited entries: {}", snapshot.visited_entries);
    for note in &snapshot.notes {
        println!("  note: {}", note.explanation());
    }
    for gap in &snapshot.gaps {
        println!("  gap: {}", gap.explanation());
    }
    let totals = &snapshot.totals;
    println!("Logical bytes: {}", bytes(totals.named_logical_bytes));
    println!("Unique logical bytes: {}", bytes(totals.unique_logical_bytes));
    println!("Unique allocated bytes: {}", bytes(totals.unique_allocated_bytes));
    println!("Unshared allocated bytes: {}", bytes(totals.unique_private_bytes));
    if totals.private_size_unknown > 0 {
        println!(
            "Unshared size not reported for {} files",
            totals.private_size_unknown
        );
    }
    println!("Files that may share blocks: {}", totals.may_share_block_files);
    if totals.share_flag_unknown > 0 {
        println!("Share flag not reported for {} files", totals.share_flag_unknown);
    }
    println!("Potentially reclaimable: none qualified");
    println!();
    println!("Preview: {}", freshness(&plan.preview));
    for reason in &plan.preview.reasons {
        println!("  {}: {}", reason.code, reason.detail);
    }
    println!(
        "  {}: {}",
        plan.preview.execution_reason.code, plan.preview.execution_reason.detail
    );
    println!("{}", plan.statement);
    for finding in &plan.findings {
        println!(
            "  [{}] {} ({} items, {})",
            finding.state.title(),
            finding.display_path(),
            finding.item_count,
            bytes(finding.named_logical_bytes)
        );
    }
    if plan.excluded_count > 0 {
        println!(
            "  {} excluded from this preview ({} by path, {} by class)",
            plan.excluded_count, plan.excluded_by_path, plan.excluded_by_class
        );
    }
    for agent in &snapshot.agents {
        println!();
        println!(
            "Agent layout: {} {} at {}",
            agent.family.as_str(),
            agent.layout.as_str(),
            agent.display_path()
        );
        for count in &agent.counts {
            println!("  {}: {}", count.label, count.value);
        }
        for limitation in &agent.limitations {
            println!("  limitation: {limitation}");
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Info { json } => {
            let info = BuildInfo::current();
            let host = custos_platform::host_facts();
            if json {
                println!("{}", json!({ "build": info, "host": host }));
            } else {
                println!("Custos {} (rule set {})", info.product_version, info.rule_version);
                println!("Mutation enabled: {}", info.mutation_enabled);
                println!("macOS {} on {}", host.operating_system_version, host.architecture);
            }
            ExitCode::SUCCESS
        }
        Command::Scan {
            path,
            json,
            max_entries,
            max_depth,
            workers,
            exclude,
            exclude_class,
        } => {
            let budget = ScanBudget::new(max_entries, max_depth, workers);
            let platform = custos_platform::native();
            let snapshot = scan(&platform, &path, budget, &CancelToken::new(), &mut |_| {});
            let current = Revalidation {
                root_state: platform.root_state(&path),
                processes: platform.processes(),
            };
            let preview = PreviewStatus::evaluate(Some((&snapshot, 1)), 1, current, platform.now_ms());
            let exclusions = PlanExclusions {
                paths: exclude.iter().map(String::as_str).collect(),
                kinds: exclude_class,
            };
            let plan = CleanupPlan::make(&snapshot.findings, &exclusions, preview);
            if json {
                println!("{}", json!({ "snapshot": snapshot, "plan": plan }));
            } else {
                print_summary(&snapshot, &plan);
            }
            if snapshot.gaps.iter().any(root_was_not_scanned) {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Command::Move {
            state_dir,
            grant,
            finding,
            json,
        } => {
            let session = Session::open(custos_platform::native(), Path::new(&state_dir));
            match session.scan(grant, &mut |_| {}) {
                Ok(outcome) if !outcome.accepted => {
                    eprintln!("The scan was not kept, so nothing was moved.");
                    ExitCode::FAILURE
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
                Ok(_) => match session.move_finding(grant, &finding) {
                    Ok(outcome) => {
                        print_mutation(&outcome, json);
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::FAILURE
                    }
                },
            }
        }
        Command::Restore {
            state_dir,
            item,
            json,
        } => {
            let session = Session::open(custos_platform::native(), Path::new(&state_dir));
            match session.restore_custody(item) {
                Ok(outcome) => {
                    print_mutation(&outcome, json);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Custody { state_dir, json } => {
            let session = Session::open(custos_platform::native(), Path::new(&state_dir));
            match session.list_custody() {
                Ok(items) => {
                    if json {
                        match serde_json::to_string(&items) {
                            Ok(body) => println!("{body}"),
                            Err(_) => eprintln!("Custos could not encode the custody list."),
                        }
                    } else if items.is_empty() {
                        println!("No custody items.");
                    } else {
                        for item in items {
                            println!(
                                "{} [{}] {}/{} -> {}/{}",
                                item.id,
                                item.state.as_str(),
                                item.source_parent,
                                item.source_name,
                                item.custody_parent,
                                item.custody_name
                            );
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn print_mutation(outcome: &custos_session::MutationOutcome, json: bool) {
    if json {
        match serde_json::to_string(outcome) {
            Ok(body) => println!("{body}"),
            Err(_) => eprintln!("Custos could not encode the mutation outcome."),
        }
        return;
    }
    let status = match outcome.status {
        custos_session::MutationStatus::Moved => "moved",
        custos_session::MutationStatus::Restored => "restored",
        custos_session::MutationStatus::OccupiedIdentical => "occupiedIdentical",
        custos_session::MutationStatus::Skipped => "skipped",
        custos_session::MutationStatus::Refused => "refused",
    };
    println!("{status}: {}", outcome.detail);
}

fn root_was_not_scanned(gap: &CoverageGap) -> bool {
    match gap {
        CoverageGap::RootUnavailable { .. }
        | CoverageGap::NotDirectory
        | CoverageGap::ContainmentUnavailable => true,
        CoverageGap::AccessDenied { .. }
        | CoverageGap::UnreadableName { .. }
        | CoverageGap::VolumeBoundary { .. }
        | CoverageGap::DescentRefused { .. }
        | CoverageGap::IdentityChanged { .. }
        | CoverageGap::EntryBudget
        | CoverageGap::DepthBudget
        | CoverageGap::Cancelled
        | CoverageGap::ListingFailed { .. }
        | CoverageGap::WorkerFailed { .. } => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_root_fails_the_command() {
        assert!(root_was_not_scanned(&CoverageGap::ContainmentUnavailable));
        assert!(root_was_not_scanned(&CoverageGap::RootUnavailable { code: 13 }));
        assert!(root_was_not_scanned(&CoverageGap::NotDirectory));
        assert!(!root_was_not_scanned(&CoverageGap::EntryBudget));
        assert!(!root_was_not_scanned(&CoverageGap::AccessDenied {
            path: "locked".to_owned()
        }));
    }

    #[test]
    fn class_names_are_parsed_by_stable_identifier_only() {
        assert_eq!(parse_kind("credentialFile"), Ok(FindingKind::CredentialFile));
        assert!(parse_kind("CredentialFile").is_err());
        assert!(parse_kind("Credential files").is_err());
        let message = parse_kind("futureKind").expect_err("unknown");
        assert!(message.contains("packageOrBuildDirectory"));
        let cli = Cli::try_parse_from(["custos", "scan", "/tmp", "--exclude-class", "databaseFile"])
            .expect("parse");
        let Command::Scan { exclude_class, .. } = cli.command else {
            panic!("expected scan");
        };
        assert_eq!(exclude_class, vec![FindingKind::DatabaseFile]);
        assert!(Cli::try_parse_from(["custos", "scan", "/tmp", "--exclude-class", "nope"]).is_err());
    }
}
