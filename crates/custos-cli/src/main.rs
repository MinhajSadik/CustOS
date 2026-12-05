use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use custos_core::{
    CleanupPlan, CoverageGap, DEFAULT_SCAN_DEPTH, FindingKind, MAXIMUM_CATALOG_ENTRIES,
    MAXIMUM_DIRECTORY_WORKERS, PreviewStatus, PreviewValidity, ScanBudget, ScanSnapshot,
    SnapshotCoverage,
};
use custos_session::{BuildInfo, MutationOutcome, MutationStatus, Session, SessionError};
use serde_json::json;

#[derive(Debug, Parser)]
#[command(
    name = "custos",
    version,
    about = "Custos inventory and gated Go / Homebrew cache custody. Metadata-only; purge stays off.",
    after_help = "Examples:\n  custos scan\n  custos scan ~/Library/Caches\n  custos move\n  custos custody\n  custos restore\n\nInstall:\n  ./scripts/install-cli.sh"
)]
struct Cli {
    #[arg(long, global = true, value_name = "DIR")]
    state_dir: Option<PathBuf>,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Info,
    Scan {
        path: Option<String>,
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
        target: Option<String>,
    },
    Restore {
        item: Option<i64>,
    },
    Custody,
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

fn default_scan_root() -> String {
    if cfg!(target_os = "macos") {
        "/".to_owned()
    } else {
        "/".to_owned()
    }
}

fn default_state_directory() -> Result<PathBuf, String> {
    if let Ok(override_dir) = env::var("CUSTOS_STATE_DIR") {
        let path = PathBuf::from(override_dir);
        if path.is_absolute() {
            return Ok(path);
        }
        return Err("CUSTOS_STATE_DIR must be an absolute path.".to_owned());
    }
    if env::var_os("CUSTOS_TEST_ISOLATION").is_some() {
        return Err(
            "Test isolation is on. Pass --state-dir or set CUSTOS_STATE_DIR to a disposable folder."
                .to_owned(),
        );
    }
    #[cfg(target_os = "macos")]
    {
        let home = env::var_os("HOME").ok_or_else(|| "HOME is not set.".to_owned())?;
        Ok(PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Custos"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let home = env::var_os("HOME").ok_or_else(|| "HOME is not set.".to_owned())?;
        Ok(PathBuf::from(home).join(".config").join("custos"))
    }
}

fn resolve_state_dir(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    match explicit {
        Some(path) if path.is_absolute() => Ok(path),
        Some(_) => Err("--state-dir must be an absolute path.".to_owned()),
        None => default_state_directory(),
    }
}

fn open_session(state_dir: &Path) -> Session<custos_platform::NativePlatform> {
    Session::open(custos_platform::native(), state_dir)
}

fn print_summary(snapshot: &ScanSnapshot, plan: &CleanupPlan, grant_id: i64) {
    println!("Folder: {}", snapshot.root_path);
    println!("Grant: {grant_id}");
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
    println!("Potentially reclaimable: none (a move does not free space)");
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
        let action = if finding.action.is_executable() {
            "move"
        } else {
            "unavailable"
        };
        println!(
            "  [{}] {} ({action}; {} items, {})",
            finding.state.title(),
            finding.display_path(),
            finding.item_count,
            bytes(finding.named_logical_bytes)
        );
        if finding.action.is_executable() {
            println!("    finding: {}", finding.id);
        }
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
    if plan.executable_count > 0 {
        println!();
        println!("Next: custos move");
    }
}

fn print_mutation(outcome: &MutationOutcome, json: bool) {
    if json {
        match serde_json::to_string(outcome) {
            Ok(body) => println!("{body}"),
            Err(_) => eprintln!("Custos could not encode the mutation outcome."),
        }
        return;
    }
    let status = match outcome.status {
        MutationStatus::Moved => "moved",
        MutationStatus::Restored => "restored",
        MutationStatus::OccupiedIdentical => "occupiedIdentical",
        MutationStatus::Skipped => "skipped",
        MutationStatus::Refused => "refused",
    };
    println!("{status}: {}", outcome.detail);
    if let Some(id) = outcome.custody_item_id {
        println!("item: {id}");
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

fn finding_matches(finding: &custos_core::Finding, target: &str) -> bool {
    finding.id == target
        || finding.relative_path == target
        || finding.relative_path.ends_with(target)
        || finding.display_path() == target
}

fn move_targets(
    session: &Session<custos_platform::NativePlatform>,
    target: Option<&str>,
) -> Result<Vec<(i64, String, String)>, SessionError> {
    let view = session.view()?;
    let mut selected = Vec::new();
    for grant in &view.grants {
        let outcome = session.scan(grant.id, &mut |_| {})?;
        if !outcome.accepted {
            continue;
        }
        let plan = session.plan(grant.id)?;
        for finding in plan.findings {
            if !finding.action.is_executable() {
                continue;
            }
            let include = match target {
                None => true,
                Some(value) => finding_matches(&finding, value),
            };
            if include {
                selected.push((grant.id, finding.id, finding.relative_path));
            }
        }
    }
    Ok(selected)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match cli.command {
        Command::Info => {
            let info = BuildInfo::current();
            let host = custos_platform::host_facts();
            if json {
                println!("{}", json!({ "build": info, "host": host }));
            } else {
                println!("Custos {} (rule set {})", info.product_version, info.rule_version);
                println!("Mutation enabled: {}", info.mutation_enabled);
                println!("macOS {} on {}", host.operating_system_version, host.architecture);
                match default_state_directory() {
                    Ok(path) => println!("Settings: {}", path.display()),
                    Err(message) => println!("Settings: {message}"),
                }
            }
            ExitCode::SUCCESS
        }
        Command::Scan {
            path,
            max_entries,
            max_depth,
            workers,
            exclude,
            exclude_class,
        } => {
            let state_dir = match resolve_state_dir(cli.state_dir) {
                Ok(path) => path,
                Err(message) => {
                    eprintln!("{message}");
                    return ExitCode::FAILURE;
                }
            };
            let whole_device = path.is_none();
            let root = path.unwrap_or_else(default_scan_root);
            let session = open_session(&state_dir).with_budget(ScanBudget::new(
                max_entries,
                max_depth,
                workers,
            ));
            let (grant, _) = match session.add_grant(&root) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };
            for relative in &exclude {
                if let Err(error) = session.add_exclusion(grant, relative) {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            }
            for kind in &exclude_class {
                if let Err(error) = session.add_class_exclusion(Some(grant), kind.as_str()) {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            }
            let outcome = match session.scan(grant, &mut |_| {}) {
                Ok(outcome) => outcome,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };
            if !outcome.accepted {
                eprintln!("The scan was not kept.");
                return ExitCode::FAILURE;
            }
            let plan = match session.plan(grant) {
                Ok(plan) => plan,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };
            if json {
                println!(
                    "{}",
                    json!({
                        "stateDir": state_dir,
                        "grantId": grant,
                        "snapshot": outcome.snapshot,
                        "plan": plan,
                    })
                );
            } else {
                if whole_device {
                    #[cfg(target_os = "macos")]
                    {
                        println!(
                            "Scanning the whole Mac from / (metadata only; many system folders will be skipped)."
                        );
                    }
                    #[cfg(not(target_os = "macos"))]
                    {
                        println!(
                            "Scanning from / (metadata only; many system folders will be skipped)."
                        );
                    }
                    println!("Settings: {}", state_dir.display());
                    println!();
                }
                print_summary(&outcome.snapshot, &plan, grant);
            }
            if outcome.snapshot.gaps.iter().any(root_was_not_scanned) {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Command::Move { target } => {
            let state_dir = match resolve_state_dir(cli.state_dir) {
                Ok(path) => path,
                Err(message) => {
                    eprintln!("{message}");
                    return ExitCode::FAILURE;
                }
            };
            let session = open_session(&state_dir);
            let targets = match move_targets(&session, target.as_deref()) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };
            if targets.is_empty() {
                if json {
                    println!("[]");
                } else {
                    println!("Nothing to move. Run `custos scan` first.");
                }
                return ExitCode::SUCCESS;
            }
            let mut outcomes = Vec::new();
            for (grant, finding_id, relative) in targets {
                match session.move_finding(grant, &finding_id) {
                    Ok(outcome) => {
                        if !json {
                            println!("{relative}");
                            print_mutation(&outcome, false);
                        }
                        outcomes.push(outcome);
                    }
                    Err(error) => {
                        eprintln!("{relative}: {error}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            if json {
                match serde_json::to_string(&outcomes) {
                    Ok(body) => println!("{body}"),
                    Err(_) => eprintln!("Custos could not encode the mutation outcomes."),
                }
            }
            ExitCode::SUCCESS
        }
        Command::Restore { item } => {
            let state_dir = match resolve_state_dir(cli.state_dir) {
                Ok(path) => path,
                Err(message) => {
                    eprintln!("{message}");
                    return ExitCode::FAILURE;
                }
            };
            let session = open_session(&state_dir);
            let ids = match item {
                Some(id) => vec![id],
                None => match session.list_custody() {
                    Ok(items) => items
                        .into_iter()
                        .filter(|row| {
                            matches!(
                                row.state,
                                custos_store::CustodyState::CustodyConfirmed
                                    | custos_store::CustodyState::OccupiedIdentical
                            )
                        })
                        .map(|row| row.id)
                        .collect(),
                    Err(error) => {
                        eprintln!("{error}");
                        return ExitCode::FAILURE;
                    }
                },
            };
            if ids.is_empty() {
                if json {
                    println!("[]");
                } else {
                    println!("Nothing to restore.");
                }
                return ExitCode::SUCCESS;
            }
            let mut outcomes = Vec::new();
            for id in ids {
                match session.restore_custody(id) {
                    Ok(outcome) => {
                        if !json {
                            print_mutation(&outcome, false);
                        }
                        outcomes.push(outcome);
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            if json {
                match serde_json::to_string(&outcomes) {
                    Ok(body) => println!("{body}"),
                    Err(_) => eprintln!("Custos could not encode the mutation outcomes."),
                }
            }
            ExitCode::SUCCESS
        }
        Command::Custody => {
            let state_dir = match resolve_state_dir(cli.state_dir) {
                Ok(path) => path,
                Err(message) => {
                    eprintln!("{message}");
                    return ExitCode::FAILURE;
                }
            };
            let session = open_session(&state_dir);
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

    #[test]
    fn scan_without_path_is_accepted() {
        let cli = Cli::try_parse_from(["custos", "scan"]).expect("parse");
        let Command::Scan { path, .. } = cli.command else {
            panic!("expected scan");
        };
        assert!(path.is_none());
    }
}
