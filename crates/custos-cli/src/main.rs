use std::process::ExitCode;

use clap::{Parser, Subcommand};
use custos_core::{
    CleanupPlan, CoverageGap, DEFAULT_SCAN_DEPTH, MAXIMUM_CATALOG_ENTRIES, MAXIMUM_DIRECTORY_WORKERS,
    ScanBudget, ScanSnapshot,
};
use custos_scan::{CancelToken, scan};
use custos_session::BuildInfo;
use serde_json::json;

#[derive(Debug, Parser)]
#[command(
    name = "custos",
    version,
    about = "Read-only Custos inventory. It reads names, sizes, and identifiers, never file contents, and it never moves or deletes files."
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
    },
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
        println!("  {} excluded from this preview", plan.excluded_count);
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
        } => {
            let budget = ScanBudget::new(max_entries, max_depth, workers);
            let snapshot = scan(
                &custos_platform::native(),
                &path,
                budget,
                &CancelToken::new(),
                &mut |_| {},
            );
            let plan = CleanupPlan::make(&snapshot.findings, &exclude);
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
    }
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
}
