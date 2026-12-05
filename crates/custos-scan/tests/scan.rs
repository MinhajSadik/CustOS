#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use custos_core::{
    ActivityEvidence, AgentFamily, AgentLayout, CleanupPlan, CoverageGap, CoverageNote, DirectoryJob,
    FindingKind, HostFacts, LifecycleState, PlanExclusions, PreviewStatus, ProcessObservation, Revalidation,
    RootState, ScanBudget, ScanSnapshot, VolumeReading, HOMEBREW_CACHE_PRODUCER_VERSION,
};
use custos_core::homebrew_cache::PRUNE_AGE_SECONDS;
use custos_platform::{MacPlatform, MacRoot};
use custos_scan::{CancelToken, DirectoryPage, PreparedRoot, ScanPlatform, scan};

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, contents).expect("write");
}

fn run(path: &Path) -> ScanSnapshot {
    scan(
        &MacPlatform::new(),
        path.to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    )
}

struct Restore<'a>(&'a Path, u32);

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(self.1));
    }
}

struct Instrumented {
    inner: MacPlatform,
    delay: Duration,
    active: AtomicUsize,
    peak: AtomicUsize,
    listings: AtomicUsize,
    processes: ProcessObservation,
    panic_on: Option<&'static str>,
    cancel_after: Mutex<Option<(usize, CancelToken)>>,
}

impl Instrumented {
    fn new(delay: Duration) -> Self {
        Self {
            inner: MacPlatform::new(),
            delay,
            active: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            listings: AtomicUsize::new(0),
            processes: ProcessObservation::default(),
            panic_on: None,
            cancel_after: Mutex::new(None),
        }
    }
}

impl ScanPlatform for Instrumented {
    type Root = MacRoot;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
        self.inner.prepare_root(path)
    }

    fn list(&self, root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
        let current = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(current, Ordering::SeqCst);
        let count = self.listings.fetch_add(1, Ordering::SeqCst) + 1;
        if let Some((limit, token)) = self.cancel_after.lock().expect("lock").as_ref()
            && count >= *limit
        {
            token.request();
        }
        thread::sleep(self.delay);
        let result = if self.panic_on == Some(job.relative_path.as_str()) {
            self.active.fetch_sub(1, Ordering::SeqCst);
            panic!("injected listing failure");
        } else {
            self.inner.list(root, job, cancel)
        };
        self.active.fetch_sub(1, Ordering::SeqCst);
        result
    }

    fn volume(&self, path: &str) -> VolumeReading {
        self.inner.volume(path)
    }

    fn processes(&self) -> ProcessObservation {
        self.processes
    }

    fn host(&self) -> HostFacts {
        self.inner.host()
    }

    fn now_ms(&self) -> i64 {
        self.inner.now_ms()
    }
}

#[test]
fn scan_accounts_for_links_sparse_files_and_refuses_symlink_descent() {
    let root = tempfile::tempdir().expect("root");
    let outside = tempfile::tempdir().expect("outside");
    fs::write(outside.path().join("secret"), "outside-secret").expect("secret");
    let dense = root.path().join("dense");
    fs::write(&dense, vec![0x61u8; 16_384]).expect("dense");
    fs::hard_link(&dense, root.path().join("alias")).expect("link");
    let sparse = fs::File::create_new(root.path().join("sparse")).expect("sparse");
    sparse.set_len(8 * 1024 * 1024).expect("truncate");
    drop(sparse);
    symlink(outside.path(), root.path().join("linked-dir")).expect("symlink");
    let canary = root.path().join("notes.txt");
    fs::write(&canary, "CANARY_FILE_BODY_9f3a").expect("canary");
    fs::set_permissions(&canary, fs::Permissions::from_mode(0o000)).expect("chmod");
    let _restore = Restore(&canary, 0o600);

    let snapshot = run(root.path());
    let canary_bytes = "CANARY_FILE_BODY_9f3a".len() as i64;
    assert!(snapshot.is_complete(), "{:?}", snapshot.gaps);
    assert_eq!(snapshot.totals.regular_names, 4);
    assert_eq!(snapshot.totals.unique_regular_files, 3);
    assert_eq!(snapshot.totals.symlinks, 1);
    assert_eq!(
        snapshot.totals.named_logical_bytes,
        16_384 * 2 + 8 * 1024 * 1024 + canary_bytes
    );
    assert_eq!(
        snapshot.totals.unique_logical_bytes,
        16_384 + 8 * 1024 * 1024 + canary_bytes
    );
    assert!(snapshot.totals.unique_allocated_bytes < snapshot.totals.unique_logical_bytes);
    let summary = snapshot.textual_summary();
    assert!(!summary.contains("CANARY_FILE_BODY_9f3a"));
    assert!(!summary.contains("outside-secret"));
    assert_eq!(snapshot.executable_findings(), 0);
}

#[test]
fn agent_layouts_are_metadata_only_and_caches_stay_inactionable() {
    let temp = tempfile::tempdir().expect("root");
    let root = temp.path();
    write(
        &root.join(".claude/projects/alpha/session.jsonl"),
        "CANARY_TRANSCRIPT",
    );
    write(
        &root.join(".claude/projects/alpha/session.orphaned-1.jsonl"),
        "old",
    );
    write(&root.join(".claude/projects/alpha/memory/MEMORY.md"), "memory");
    write(&root.join(".claude/settings.json"), "{}");
    write(&root.join(".claude/.credentials.json"), "secret");
    write(&root.join(".claude/file-history/sess/file"), "checkpoint");
    write(&root.join(".codex/history.jsonl"), "CANARY_CODEX_HISTORY");
    write(&root.join(".codex/auth.json"), "auth");
    write(&root.join(".codex/config.toml"), "config");
    write(&root.join(".codex/sessions/2026/12/01/rollout.jsonl"), "thread");
    write(&root.join(".copilot/config.json"), "CANARY_COPILOT_CONFIG");
    write(&root.join(".copilot/settings.json"), "{}");
    write(&root.join(".copilot/session-store.db"), "store");
    write(
        &root.join(".copilot/session-state/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee/events.jsonl"),
        "events",
    );
    write(
        &root.join(
            ".copilot/session-state/aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee/checkpoints/plan.md",
        ),
        "checkpoint",
    );
    write(
        &root.join("claude-501/demo/session/scratchpad/draft.txt"),
        "draft",
    );
    write(&root.join("scratchpad/note.txt"), "not-a-scratchpad");
    write(&root.join("node_modules/leftpad/index.js"), "package");
    write(&root.join("node_modules/.env"), "token");
    write(&root.join(".turbo/cache.bin"), "turbo");
    write(&root.join(".parcel-cache/content"), "parcel");
    write(&root.join(".pytest_cache/v/cache"), "pytest");
    write(&root.join(".venv/bin/python"), "python");
    write(&root.join("venv/lib/site.py"), "venv");
    write(&root.join(".angular/cache/x"), "angular");
    write(&root.join(".nuxt/dist/x"), "nuxt");
    write(&root.join(".output/server/x"), "output");
    write(&root.join(".svelte-kit/output/x"), "svelte");
    write(&root.join(".git/HEAD"), "ref: refs/heads/main");
    write(&root.join(".env"), "keep");
    write(&root.join("target/debug/app"), "ambiguous-target");
    write(&root.join("dist/index.js"), "ambiguous-dist");

    let snapshot = run(root);
    let summary = snapshot.textual_summary();
    assert!(!summary.contains("CANARY_TRANSCRIPT"));
    assert!(!summary.contains("CANARY_CODEX_HISTORY"));
    assert!(!summary.contains("CANARY_COPILOT_CONFIG"));
    assert!(!summary.contains("token"));
    let count = |report: &custos_core::AgentReport, label: &str| {
        report
            .counts
            .iter()
            .find(|count| count.label == label)
            .map(|count| count.value)
    };
    let claude = snapshot
        .agents
        .iter()
        .find(|agent| agent.family == AgentFamily::ClaudeCode && agent.layout == AgentLayout::StateHome)
        .expect("claude state home");
    assert_eq!(count(claude, "Project directories"), Some(1));
    assert_eq!(count(claude, "Transcript files"), Some(1));
    assert_eq!(count(claude, "Superseded transcript files"), Some(1));
    assert_eq!(count(claude, "Checkpoint directories"), Some(1));
    assert_eq!(count(claude, "Memory directories"), Some(1));
    assert_eq!(claude.version, None);
    let codex = snapshot
        .agents
        .iter()
        .find(|agent| agent.family == AgentFamily::Codex && agent.layout == AgentLayout::StateHome)
        .expect("codex state home");
    assert_eq!(count(codex, "JSONL files under sessions"), Some(1));
    assert!(
        codex
            .evidence
            .iter()
            .any(|reason| reason.code == "agent.codex.session-directory-unconfirmed")
    );
    let copilot = snapshot
        .agents
        .iter()
        .find(|agent| agent.family == AgentFamily::CopilotCli && agent.layout == AgentLayout::StateHome)
        .expect("copilot state home");
    assert_eq!(count(copilot, "Session directories"), Some(1));
    assert_eq!(count(copilot, "Session event logs"), Some(1));
    assert_eq!(count(copilot, "Checkpoint directories"), Some(1));
    assert!(
        copilot
            .evidence
            .iter()
            .any(|reason| reason.code == "agent.copilot.session-state-present")
    );
    assert!(
        snapshot
            .agents
            .iter()
            .any(|agent| agent.layout == AgentLayout::Scratchpad)
    );
    assert!(
        !snapshot
            .agents
            .iter()
            .any(|agent| agent.layout == AgentLayout::Scratchpad && agent.relative_path == "scratchpad")
    );
    let has = |path: &str, check: &dyn Fn(&custos_core::Finding) -> bool| {
        snapshot
            .findings
            .iter()
            .any(|finding| finding.relative_path == path && check(finding))
    };
    assert!(has("node_modules", &|finding| finding.state
        == LifecycleState::ReviewRequired));
    assert!(has("node_modules/.env", &|finding| finding.state
        == LifecycleState::Retained));
    assert!(has(".turbo", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
            && finding.state == LifecycleState::ReviewRequired
            && !finding.action.is_executable()
    }));
    assert!(has(".parcel-cache", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory && !finding.action.is_executable()
    }));
    assert!(has(".pytest_cache", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has(".venv", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has("venv", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has(".angular", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has(".nuxt", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has(".output", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has(".svelte-kit", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
    }));
    assert!(has(".copilot", &|finding| {
        finding.kind == FindingKind::CopilotDirectory
            && finding.state == LifecycleState::Retained
            && !finding.action.is_executable()
    }));
    assert!(!has("target", &|_| true));
    assert!(!has("dist", &|_| true));
    assert!(has(".git", &|finding| finding.kind
        == FindingKind::SourceControlDirectory));
    assert!(has(".env", &|finding| finding.kind == FindingKind::CredentialFile));
    assert_eq!(snapshot.executable_findings(), 0);
    let preview = PreviewStatus::evaluate(Some((&snapshot, 1)), 0, Revalidation::at_scan(&snapshot), 0);
    let plan = CleanupPlan::make(
        &snapshot.findings,
        &PlanExclusions::paths(["node_modules"]),
        preview,
    );
    assert_eq!(plan.executable_count, 0);
    assert!(!plan.findings.iter().any(
        |finding| finding.relative_path == "node_modules" || finding.relative_path == "node_modules/.env"
    ));
    assert!(
        plan.findings
            .iter()
            .any(|finding| finding.relative_path == ".env")
    );
}

#[test]
fn library_caches_children_are_review_only_application_caches() {
    let temp = tempfile::tempdir().expect("root");
    let root = temp.path();
    write(
        &root.join("Library/Caches/com.example.app/CANARY_CACHE_BLOB"),
        "cache-bytes",
    );
    write(&root.join("Library/Caches/com.example.app/.env"), "secret");
    write(&root.join("Library/Caches/go-build/README"), "Go build cache");
    write(
        &root.join("Projects/Caches/com.other.app/blob"),
        "not-under-library",
    );
    write(&root.join("Library/Application Support/com.example.app/data"), "support");

    let snapshot = run(root);
    assert!(!snapshot.textual_summary().contains("CANARY_CACHE_BLOB"));
    assert!(!snapshot.textual_summary().contains("secret"));
    let has = |path: &str, check: &dyn Fn(&custos_core::Finding) -> bool| {
        snapshot
            .findings
            .iter()
            .any(|finding| finding.relative_path == path && check(finding))
    };
    assert!(has("Library/Caches/com.example.app", &|finding| {
        finding.kind == FindingKind::ApplicationCacheDirectory
            && finding.state == LifecycleState::ReviewRequired
            && !finding.action.is_executable()
            && finding
                .reasons
                .iter()
                .any(|reason| reason.code == "review.application-cache-directory")
    }));
    assert!(has("Library/Caches/com.example.app/.env", &|finding| {
        finding.kind == FindingKind::CredentialFile && finding.state == LifecycleState::Retained
    }));
    assert!(has("Library/Caches/go-build", &|finding| {
        finding.kind == FindingKind::PackageOrBuildDirectory
            && finding.state == LifecycleState::ReviewRequired
            && !finding.action.is_executable()
    }));
    assert!(!has("Library/Caches", &|_| true));
    assert!(!has("Projects/Caches/com.other.app", &|_| true));
    assert!(!has("Library/Application Support/com.example.app", &|_| true));
    assert_eq!(snapshot.executable_findings(), 0);
    let preview = PreviewStatus::evaluate(Some((&snapshot, 1)), 0, Revalidation::at_scan(&snapshot), 0);
    let plan = CleanupPlan::make(&snapshot.findings, &PlanExclusions::default(), preview);
    assert_eq!(plan.executable_count, 0);
    assert!(
        plan.findings.iter().all(|finding| !finding.action.is_executable()),
        "{:?}",
        plan.findings
    );
}

#[test]
fn denied_directory_and_budgets_stay_partial() {
    let temp = tempfile::tempdir().expect("root");
    let root = temp.path();
    let blocked = root.join("blocked");
    fs::create_dir_all(&blocked).expect("mkdir");
    fs::write(blocked.join("secret"), "hidden").expect("write");
    fs::set_permissions(&blocked, fs::Permissions::from_mode(0o000)).expect("chmod");
    let _restore = Restore(&blocked, 0o700);
    write(&root.join("visible"), "visible");
    write(&root.join("nest/child"), "deep");

    let denied = run(root);
    assert!(denied.gaps.contains(&CoverageGap::AccessDenied {
        path: "blocked".to_owned()
    }));
    assert!(!denied.is_complete());
    assert!(!denied.textual_summary().contains("hidden"));
    assert!(denied.totals.unique_logical_bytes > 0);

    let missing = run(&root.join("absent"));
    assert!(!missing.is_complete());
    assert_eq!(missing.visited_entries, 0);

    let platform = MacPlatform::new();
    let path = root.to_str().expect("utf8");
    let capped = scan(
        &platform,
        path,
        ScanBudget::new(1, 64, 2),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(capped.gaps.contains(&CoverageGap::EntryBudget));
    assert_eq!(capped.visited_entries, 1);
    assert_eq!(capped.totals.regular_names, 0);

    let shallow = scan(
        &platform,
        path,
        ScanBudget::new(100, 0, 1),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(shallow.gaps.contains(&CoverageGap::DepthBudget));
    assert_eq!(shallow.totals.regular_names, 0);
}

#[test]
fn cancellation_and_worker_cap() {
    let temp = tempfile::tempdir().expect("root");
    for index in 0..6 {
        write(&temp.path().join(format!("dir{index}/file")), "x");
    }
    let path = temp.path().to_str().expect("utf8");
    let platform = Instrumented::new(Duration::from_millis(50));
    let snapshot = scan(
        &platform,
        path,
        ScanBudget::new(100_000, 8, 8),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(snapshot.peak_directory_workers <= 2);
    assert_eq!(snapshot.peak_directory_workers, 2);
    assert!(platform.peak.load(Ordering::SeqCst) <= 2);
    assert!(!snapshot.gaps.contains(&CoverageGap::Cancelled));
    assert!(snapshot.is_complete());

    let cancel = CancelToken::new();
    cancel.request();
    let cancelled = scan(
        &MacPlatform::new(),
        path,
        ScanBudget::read_only_default(),
        &cancel,
        &mut |_| {},
    );
    assert!(cancelled.gaps.contains(&CoverageGap::Cancelled));
    assert!(!cancelled.is_complete());
    assert_eq!(cancelled.visited_entries, 1);
}

#[test]
fn cancellation_during_listing_is_acknowledged_quickly() {
    let temp = tempfile::tempdir().expect("root");
    for index in 0..40 {
        write(&temp.path().join(format!("dir{index}/file")), "x");
    }
    let path = temp.path().to_str().expect("utf8").to_owned();
    let platform = Instrumented::new(Duration::from_millis(40));
    let cancel = CancelToken::new();
    let requested = Mutex::new(None::<Instant>);
    let snapshot = thread::scope(|scope| {
        let handle = scope.spawn(|| {
            scan(
                &platform,
                &path,
                ScanBudget::read_only_default(),
                &cancel,
                &mut |_| {},
            )
        });
        thread::sleep(Duration::from_millis(120));
        *requested.lock().expect("lock") = Some(Instant::now());
        cancel.request();
        handle.join().expect("scan thread")
    });
    let latency = requested.lock().expect("lock").expect("requested").elapsed();
    assert!(snapshot.was_cancelled());
    assert!(snapshot.visited_entries < 81);
    assert!(
        latency < Duration::from_millis(250),
        "cancellation took {latency:?}"
    );
}

#[test]
fn cancellation_from_inside_a_listing_stops_new_work() {
    let temp = tempfile::tempdir().expect("root");
    for index in 0..10 {
        write(&temp.path().join(format!("dir{index}/file")), "x");
    }
    let platform = Instrumented::new(Duration::ZERO);
    let cancel = CancelToken::new();
    *platform.cancel_after.lock().expect("lock") = Some((3, cancel.clone()));
    let snapshot = scan(
        &platform,
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &cancel,
        &mut |_| {},
    );
    assert!(snapshot.was_cancelled());
    assert!(platform.listings.load(Ordering::SeqCst) <= 4);
}

#[test]
fn panicking_listing_becomes_a_partial_result() {
    let temp = tempfile::tempdir().expect("root");
    write(&temp.path().join("good/file"), "x");
    write(&temp.path().join("bad/file"), "x");
    let mut platform = Instrumented::new(Duration::ZERO);
    platform.panic_on = Some("bad");
    let snapshot = scan(
        &platform,
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(snapshot.gaps.contains(&CoverageGap::WorkerFailed {
        path: "bad".to_owned()
    }));
    assert!(!snapshot.is_complete());
    assert_eq!(snapshot.totals.regular_names, 1);
}

#[test]
fn root_symlink_is_followed_once() {
    let real = tempfile::tempdir().expect("real");
    let link_parent = tempfile::tempdir().expect("link parent");
    fs::write(real.path().join("payload"), vec![0x62u8; 32]).expect("payload");
    let link = link_parent.path().join("alias");
    symlink(real.path(), &link).expect("symlink");
    let snapshot = run(&link);
    assert_eq!(snapshot.totals.unique_logical_bytes, 32);
    let followed: Vec<String> = snapshot
        .notes
        .iter()
        .map(|note| match note {
            CoverageNote::RootSymlinkFollowed { resolved_path } => resolved_path.clone(),
        })
        .collect();
    let expected = fs::canonicalize(real.path()).expect("canonical");
    assert_eq!(followed, vec![expected.to_str().expect("utf8").to_owned()]);
    assert!(snapshot.is_complete());
    let metadata = fs::metadata(real.path()).expect("metadata");
    let state = snapshot.root_state.expect("root state");
    assert_eq!(state.identity.device, metadata.dev());
    assert_eq!(state.identity.inode, metadata.ino());
    assert_eq!(state.permissions, metadata.mode() & 0o7777);
    assert_eq!(state.owner, metadata.uid());
    assert_eq!(state.group, metadata.gid());
    assert_eq!(
        state.effective_access,
        RootState::READ | RootState::WRITE | RootState::SEARCH
    );
    assert_eq!(
        MacPlatform::new().root_state(link.to_str().expect("utf8")),
        Some(state)
    );
    let missing = run(&link_parent.path().join("missing"));
    assert_eq!(missing.root_state, None);
    assert_eq!(
        MacPlatform::new().root_state(link_parent.path().join("missing").to_str().expect("utf8")),
        None
    );
}

#[test]
fn progress_is_reported_and_ends_with_the_final_count() {
    let temp = tempfile::tempdir().expect("root");
    for index in 0..1200 {
        write(&temp.path().join(format!("d{}/f{index}", index % 3)), "");
    }
    let mut seen = Vec::new();
    let snapshot = scan(
        &MacPlatform::new(),
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |visited| seen.push(visited),
    );
    assert_eq!(snapshot.visited_entries, 1204);
    assert_eq!(seen.first(), Some(&500));
    assert_eq!(seen.last(), Some(&1204));
    assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn observed_agent_process_puts_agent_findings_on_hold() {
    let temp = tempfile::tempdir().expect("root");
    write(&temp.path().join(".claude/settings.json"), "{}");
    write(&temp.path().join(".git/HEAD"), "x");
    let mut platform = Instrumented::new(Duration::ZERO);
    platform.processes = ProcessObservation {
        claude_name_observed: true,
        ..ProcessObservation::default()
    };
    let snapshot = scan(
        &platform,
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    let claude = snapshot
        .findings
        .iter()
        .find(|finding| finding.relative_path == ".claude")
        .expect("claude");
    assert_eq!(claude.state, LifecycleState::ActiveHold);
    assert_eq!(snapshot.processes, platform.processes);
    let git = snapshot
        .findings
        .iter()
        .find(|finding| finding.relative_path == ".git")
        .expect("git");
    assert_eq!(git.state, LifecycleState::Retained);
    assert_eq!(snapshot.agents[0].activity, ActivityEvidence::ProcessNameObserved);
}

#[test]
fn nested_volume_and_unicode_names_are_listed() {
    let temp = tempfile::tempdir().expect("root");
    write(&temp.path().join("Café/naïve-文件.txt"), "unicode");
    let snapshot = run(temp.path());
    assert!(snapshot.is_complete());
    assert_eq!(snapshot.totals.regular_names, 1);
    assert_eq!(snapshot.totals.named_logical_bytes, 7);
}

struct Gated {
    inner: MacPlatform,
    listings: AtomicUsize,
    halted: (Mutex<bool>, std::sync::Condvar),
}

impl Gated {
    fn new() -> Self {
        Self {
            inner: MacPlatform::new(),
            listings: AtomicUsize::new(0),
            halted: (Mutex::new(false), std::sync::Condvar::new()),
        }
    }
}

impl ScanPlatform for Gated {
    type Root = MacRoot;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
        self.inner.prepare_root(path)
    }

    fn list(&self, root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
        let number = self.listings.fetch_add(1, Ordering::SeqCst) + 1;
        if number > 3 {
            let (lock, signal) = &self.halted;
            let guard = lock.lock().expect("lock");
            let (_guard, waited) = signal
                .wait_timeout_while(guard, Duration::from_secs(10), |halted| !*halted)
                .expect("wait");
            assert!(!waited.timed_out(), "the scan never halted");
        }
        self.inner.list(root, job, cancel)
    }

    fn volume(&self, path: &str) -> VolumeReading {
        self.inner.volume(path)
    }

    fn processes(&self) -> ProcessObservation {
        ProcessObservation::default()
    }

    fn host(&self) -> HostFacts {
        self.inner.host()
    }

    fn now_ms(&self) -> i64 {
        self.inner.now_ms()
    }

    fn halted(&self) {
        let (lock, signal) = &self.halted;
        *lock.lock().expect("lock") = true;
        signal.notify_all();
    }
}

fn ten_directories_of_thirty_files() -> tempfile::TempDir {
    let temp = tempfile::tempdir().expect("root");
    for directory in 0..10 {
        for file in 0..30 {
            write(&temp.path().join(format!("d{directory}/f{file}")), "");
        }
    }
    temp
}

#[test]
fn queued_directories_are_not_listed_after_the_entry_limit() {
    let temp = ten_directories_of_thirty_files();
    let platform = Gated::new();
    let snapshot = scan(
        &platform,
        temp.path().to_str().expect("utf8"),
        ScanBudget::new(45, 64, 2),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert_eq!(snapshot.visited_entries, 45);
    let listings = platform.listings.load(Ordering::SeqCst);
    assert!(
        listings <= 5,
        "{listings} directories were listed; only the root, the two listings that reached the limit, and the two held in flight may run"
    );
    assert!(*platform.halted.0.lock().expect("lock"));
}

#[test]
fn entry_limit_reports_partial_coverage_accurately() {
    let temp = ten_directories_of_thirty_files();
    let snapshot = scan(
        &Gated::new(),
        temp.path().to_str().expect("utf8"),
        ScanBudget::new(45, 64, 2),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert_eq!(snapshot.gaps, vec![CoverageGap::EntryBudget]);
    assert!(!snapshot.is_complete());
    assert!(!snapshot.was_cancelled());
    assert_eq!(snapshot.visited_entries, 45);
    assert_eq!(
        CoverageGap::EntryBudget.explanation(),
        "The scan stopped because it reached the entry limit. The result is partial."
    );
    let complete = scan(
        &MacPlatform::new(),
        temp.path().to_str().expect("utf8"),
        ScanBudget::new(100_000, 64, 2),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(complete.is_complete());
    assert_eq!(complete.visited_entries, 311);
}

struct ClearAcl<'a>(&'a Path);

impl Drop for ClearAcl<'_> {
    fn drop(&mut self) {
        let _ = std::process::Command::new("/bin/chmod")
            .arg("-N")
            .arg(self.0)
            .status();
    }
}

fn chmod(arguments: &[&str], path: &Path) {
    let status = std::process::Command::new("/bin/chmod")
        .args(arguments)
        .arg(path)
        .status()
        .expect("chmod");
    assert!(status.success(), "chmod {arguments:?}");
}

fn touch_mtime(path: &Path, stamp: &str) {
    let status = std::process::Command::new("/usr/bin/touch")
        .args(["-t", stamp])
        .arg(path)
        .status()
        .expect("touch");
    assert!(status.success(), "touch -t {stamp}");
}

#[test]
fn go_build_cache_trim_entries_are_detected_and_plan_executable() {
    let temp = tempfile::tempdir().expect("root");
    let cache = temp.path().join("go-build");
    fs::create_dir_all(&cache).expect("cache");
    write(&cache.join("README"), "Go build cache");
    write(&cache.join("trim.txt"), "0");
    write(&cache.join("log.txt"), "");
    fs::create_dir_all(cache.join("fuzz")).expect("fuzz");
    write(&cache.join("fuzz/input"), "keep");
    for index in 0u8..=255 {
        fs::create_dir_all(cache.join(format!("{index:02x}"))).expect("hex");
    }
    let old_name = format!("{}-a", "b".repeat(64));
    let recent_name = format!("{}-d", "c".repeat(64));
    let multi_name = format!("{}-a", "d".repeat(64));
    let old_path = cache.join("ab").join(&old_name);
    let recent_path = cache.join("ab").join(&recent_name);
    let multi_path = cache.join("cd").join(&multi_name);
    let dir_entry = cache.join("ef").join(format!("{}-d", "e".repeat(64)));
    write(&old_path, "old");
    write(&recent_path, "recent");
    write(&multi_path, "multi");
    fs::create_dir_all(&dir_entry).expect("dir entry");
    let link = cache.join("cd").join(format!("{}-a", "f".repeat(64)));
    fs::hard_link(&multi_path, &link).expect("hard link");
    touch_mtime(&old_path, "202001010000");
    touch_mtime(&multi_path, "202001010000");
    touch_mtime(&dir_entry, "202001010000");

    let mut platform = Instrumented::new(Duration::ZERO);
    platform.processes = ProcessObservation::default();
    let snapshot = scan(
        &platform,
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(
        snapshot
            .findings
            .iter()
            .all(|finding| !(finding.kind == FindingKind::PackageOrBuildDirectory
                && finding.relative_path == "go-build")),
        "{:?}",
        snapshot.findings
    );
    let go_findings: Vec<_> = snapshot
        .findings
        .iter()
        .filter(|finding| finding.kind == FindingKind::GoBuildCacheEntry)
        .collect();
    assert_eq!(go_findings.len(), 1, "{:?}", snapshot.findings);
    assert_eq!(
        go_findings[0].relative_path,
        format!("go-build/ab/{old_name}")
    );
    assert_eq!(go_findings[0].state, LifecycleState::VerifiedDisposable);
    assert!(go_findings[0].action.is_executable());

    let plan = CleanupPlan::make(
        &snapshot.findings,
        &PlanExclusions::default(),
        PreviewStatus::evaluate(
            Some((&snapshot, 1)),
            0,
            Revalidation {
                root_state: snapshot.root_state,
                processes: snapshot.processes,
            },
            snapshot.scanned_at_ms,
        ),
    );
    let planned = plan
        .findings
        .iter()
        .find(|finding| finding.kind == FindingKind::GoBuildCacheEntry)
        .expect("planned go entry");
    assert_eq!(planned.state, LifecycleState::VerifiedDisposable);
    assert!(planned.action.is_executable());
    assert_eq!(plan.executable_count, 1);
    assert!(plan.potentially_reclaimable_bytes.is_none());
    assert!(!plan.preview.execution_eligible);
    assert!(
        plan.findings
            .iter()
            .filter(|finding| finding.kind != FindingKind::GoBuildCacheEntry)
            .all(|finding| !finding.action.is_executable())
    );

    platform.processes = ProcessObservation {
        go_name_observed: true,
        ..ProcessObservation::default()
    };
    let with_go = scan(
        &platform,
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(
        with_go
            .findings
            .iter()
            .all(|finding| finding.kind != FindingKind::GoBuildCacheEntry)
    );
    assert!(
        with_go
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::PackageOrBuildDirectory
                && finding.relative_path == "go-build"),
        "with go running and no eligible entries the review row must remain: {:?}",
        with_go.findings
    );
}

#[test]
fn real_go_cache_layout_is_recognized() {
    let go = std::process::Command::new("go")
        .args(["version"])
        .output()
        .expect("go version");
    assert!(go.status.success(), "go must be installed for this test");
    let version = String::from_utf8_lossy(&go.stdout);
    assert!(
        version.contains("go1.27.3"),
        "layout is pinned to Go 1.27.3, got {version}"
    );

    let temp = tempfile::tempdir().expect("root");
    let cache = temp.path().join("go-build");
    let work = temp.path().join("src");
    fs::create_dir_all(&work).expect("src");
    write(
        &work.join("go.mod"),
        "module custos.test/gocache\n\ngo 1.27\n",
    );
    write(&work.join("main.go"), "package main\nfunc main() {}\n");
    let status = std::process::Command::new("go")
        .args(["build", "-o", "out"])
        .current_dir(&work)
        .env("GOCACHE", &cache)
        .env("GOENV", "off")
        .env("GOPROXY", "off")
        .status()
        .expect("go build");
    assert!(status.success(), "go build under GOCACHE");
    assert!(cache.join("README").is_file());
    assert!(cache.join("trim.txt").is_file());
    let hex_dirs = (0u8..=255)
        .filter(|index| cache.join(format!("{index:02x}")).is_dir())
        .count();
    assert_eq!(hex_dirs, 256);

    let parent_scan = scan(
        &MacPlatform::new(),
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(
        parent_scan
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::PackageOrBuildDirectory
                && finding.relative_path == "go-build"),
        "fresh cache has no trim-eligible entries so the review row stays: {:?}",
        parent_scan.findings
    );

    let mut aged = None;
    for index in 0u8..=255 {
        let dir = cache.join(format!("{index:02x}"));
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.len() == 66 && (name.ends_with("-a") || name.ends_with("-d")) {
                let path = entry.path();
                if path.is_file() {
                    touch_mtime(&path, "202001010000");
                    aged = Some(format!("go-build/{index:02x}/{name}"));
                    break;
                }
            }
        }
        if aged.is_some() {
            break;
        }
    }
    let aged = aged.expect("go build should leave at least one -a or -d cache file");

    let aged_scan = scan(
        &MacPlatform::new(),
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(
        aged_scan
            .findings
            .iter()
            .all(|finding| !(finding.kind == FindingKind::PackageOrBuildDirectory
                && finding.relative_path == "go-build")),
        "{:?}",
        aged_scan.findings
    );
    let go_findings: Vec<_> = aged_scan
        .findings
        .iter()
        .filter(|finding| finding.kind == FindingKind::GoBuildCacheEntry)
        .map(|finding| finding.relative_path.as_str())
        .collect();
    assert!(
        go_findings.contains(&aged.as_str()),
        "expected {aged} in {go_findings:?}"
    );
}

#[test]
fn go_trim_findings_do_not_escape_a_protected_owner() {
    let temp = tempfile::tempdir().expect("root");
    let cache = temp.path().join(".claude/go-build");
    fs::create_dir_all(&cache).expect("cache");
    write(&cache.join("README"), "Go build cache");
    write(&cache.join("trim.txt"), "0");
    for index in 0u8..=255 {
        fs::create_dir_all(cache.join(format!("{index:02x}"))).expect("hex");
    }
    let old_name = format!("{}-a", "b".repeat(64));
    let old_path = cache.join("ab").join(&old_name);
    write(&old_path, "old");
    touch_mtime(&old_path, "202001010000");

    let snapshot = scan(
        &MacPlatform::new(),
        temp.path().to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    assert!(
        snapshot
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::ClaudeDirectory
                && finding.relative_path == ".claude")
    );
    assert!(
        snapshot
            .findings
            .iter()
            .all(|finding| finding.kind != FindingKind::GoBuildCacheEntry),
        "{:?}",
        snapshot.findings
    );
}

#[test]
fn an_acl_that_changes_access_to_the_root_changes_its_state() {
    let folder = tempfile::tempdir().expect("tempdir");
    write(&folder.path().join("inside/file.txt"), "x");
    let path = folder.path().to_str().expect("utf8");
    let platform = MacPlatform::new();
    let before = platform.root_state(path).expect("root state");
    let user = std::process::Command::new("/usr/bin/id")
        .arg("-un")
        .output()
        .expect("id");
    let user = String::from_utf8(user.stdout).expect("utf8").trim().to_owned();
    let _clear = ClearAcl(folder.path());
    for (entry, remaining) in [
        ("search", Some(0)),
        ("list", None),
        ("add_file", Some(RootState::READ | RootState::SEARCH)),
    ] {
        chmod(&["+a", &format!("user:{user} deny {entry}")], folder.path());
        let now = platform.root_state(path);
        assert_eq!(now.map(|state| state.effective_access), remaining, "deny {entry}");
        if let Some(now) = now {
            assert_eq!(
                (now.identity, now.permissions, now.owner, now.group),
                (before.identity, before.permissions, before.owner, before.group),
                "deny {entry} changed more than the access"
            );
        }
        chmod(&["-N"], folder.path());
        assert_eq!(
            platform.root_state(path),
            Some(before),
            "after removing deny {entry}"
        );
    }
}

struct HomebrewTimestampPatch {
    inner: MacPlatform,
    aged_paths: Vec<String>,
    now_secs: i64,
}

impl ScanPlatform for HomebrewTimestampPatch {
    type Root = MacRoot;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
        self.inner.prepare_root(path)
    }

    fn list(&self, root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
        let mut page = self.inner.list(root, job, cancel);
        let aged = self.now_secs - PRUNE_AGE_SECONDS - 60;
        for entry in &mut page.entries {
            if self.aged_paths.iter().any(|path| path == &entry.relative_path) {
                entry.modified_at = Some(aged);
                entry.changed_at = Some(aged);
            }
        }
        page
    }

    fn volume(&self, path: &str) -> VolumeReading {
        self.inner.volume(path)
    }

    fn processes(&self) -> ProcessObservation {
        ProcessObservation::default()
    }

    fn host(&self) -> HostFacts {
        self.inner.host()
    }

    fn now_ms(&self) -> i64 {
        self.now_secs.saturating_mul(1000)
    }
}

#[test]
fn homebrew_cache_age_prune_entries_are_moveable() {
    let temp = tempfile::tempdir().expect("root");
    let root = temp.path();
    let cache = root.join("Library/Caches/Homebrew");
    fs::create_dir_all(cache.join("downloads")).expect("downloads");
    fs::create_dir_all(cache.join("Cask")).expect("cask");
    write(&cache.join("wget--1.21.4"), "old-bottle");
    write(&cache.join("curl--8.0.0"), "recent-bottle");
    write(&cache.join("Cask/app--1.0.dmg"), "old-cask");
    write(&cache.join(".cleaned"), "0");
    write(&cache.join("linkage.db"), "db");
    write(&root.join("Library/Caches/com.example.app/blob"), "other");

    let now_secs = 1_700_000_000i64;
    let platform = HomebrewTimestampPatch {
        inner: MacPlatform::new(),
        aged_paths: vec![
            "Library/Caches/Homebrew/wget--1.21.4".to_owned(),
            "Library/Caches/Homebrew/Cask/app--1.0.dmg".to_owned(),
            "Library/Caches/Homebrew/.cleaned".to_owned(),
            "Library/Caches/Homebrew/linkage.db".to_owned(),
        ],
        now_secs,
    };
    let snapshot = scan(
        &platform,
        root.to_str().expect("utf8"),
        ScanBudget::read_only_default(),
        &CancelToken::new(),
        &mut |_| {},
    );
    let homebrew: Vec<_> = snapshot
        .findings
        .iter()
        .filter(|finding| finding.kind == FindingKind::HomebrewCachePruneEntry)
        .collect();
    assert_eq!(homebrew.len(), 2, "{:?}", snapshot.findings);
    assert!(homebrew.iter().any(|finding| {
        finding.relative_path == "Library/Caches/Homebrew/wget--1.21.4"
            && finding.state == LifecycleState::VerifiedDisposable
            && finding.action.is_executable()
            && finding
                .reasons
                .iter()
                .any(|reason| reason.code == "eligible.homebrew.cache.prune")
            && finding.reasons[0].detail.contains(HOMEBREW_CACHE_PRODUCER_VERSION)
    }));
    assert!(homebrew.iter().any(|finding| {
        finding.relative_path == "Library/Caches/Homebrew/Cask/app--1.0.dmg"
            && finding.action.is_executable()
    }));
    assert!(
        snapshot
            .findings
            .iter()
            .all(|finding| finding.relative_path != "Library/Caches/Homebrew/curl--8.0.0")
    );
    assert!(
        snapshot
            .findings
            .iter()
            .all(|finding| finding.relative_path != "Library/Caches/Homebrew")
    );
    assert!(snapshot.findings.iter().any(|finding| {
        finding.kind == FindingKind::ApplicationCacheDirectory
            && finding.relative_path == "Library/Caches/com.example.app"
            && !finding.action.is_executable()
    }));
    let plan = CleanupPlan::make(
        &snapshot.findings,
        &PlanExclusions::default(),
        PreviewStatus::evaluate(
            Some((&snapshot, 1)),
            0,
            Revalidation {
                root_state: snapshot.root_state,
                processes: snapshot.processes,
            },
            snapshot.scanned_at_ms,
        ),
    );
    assert_eq!(plan.executable_count, 2);
    assert!(
        plan.findings
            .iter()
            .filter(|finding| finding.kind == FindingKind::HomebrewCachePruneEntry)
            .all(|finding| finding.action.is_executable()
                && finding.state == LifecycleState::VerifiedDisposable)
    );
}
