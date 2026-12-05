#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use custos_core::{
    CoverageGap, DirectoryJob, FindingKind, HostFacts, LifecycleState, PreviewValidity, ProcessObservation,
    ScanBudget, SnapshotCoverage, VolumeReading,
};
use custos_core::homebrew_cache::PRUNE_AGE_SECONDS;
use custos_platform::{MacPlatform, MacRoot};
use custos_scan::{CancelToken, DirectoryPage, PreparedRoot, ScanPlatform};
use custos_session::{MutationStatus, Session, SessionError};
use custos_store::{ClassExclusion, CustodyState, OpenOutcome, Store};

struct Slow(Duration);

impl ScanPlatform for Slow {
    type Root = MacRoot;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
        MacPlatform::new().prepare_root(path)
    }

    fn list(&self, root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
        thread::sleep(self.0);
        MacPlatform::new().list(root, job, cancel)
    }

    fn volume(&self, path: &str) -> VolumeReading {
        MacPlatform::new().volume(path)
    }

    fn processes(&self) -> ProcessObservation {
        ProcessObservation::default()
    }

    fn host(&self) -> HostFacts {
        MacPlatform::new().host()
    }

    fn now_ms(&self) -> i64 {
        MacPlatform::new().now_ms()
    }
}

#[derive(Clone)]
struct Observed(Arc<Mutex<ProcessObservation>>);

impl Observed {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(ProcessObservation::default())))
    }

    fn set(&self, observation: ProcessObservation) {
        *self.0.lock().expect("observation") = observation;
    }
}

impl ScanPlatform for Observed {
    type Root = MacRoot;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
        MacPlatform::new().prepare_root(path)
    }

    fn list(&self, root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
        MacPlatform::new().list(root, job, cancel)
    }

    fn volume(&self, path: &str) -> VolumeReading {
        MacPlatform::new().volume(path)
    }

    fn processes(&self) -> ProcessObservation {
        *self.0.lock().expect("observation")
    }

    fn host(&self) -> HostFacts {
        MacPlatform::new().host()
    }

    fn now_ms(&self) -> i64 {
        MacPlatform::new().now_ms()
    }
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, contents).expect("write");
}

fn workspace() -> tempfile::TempDir {
    let temp = tempfile::tempdir().expect("workspace");
    write(&temp.path().join("node_modules/pkg/index.js"), "x");
    write(&temp.path().join(".env"), "x");
    write(&temp.path().join(".git/HEAD"), "x");
    for index in 0..30 {
        write(&temp.path().join(format!("dir{index}/file")), "x");
    }
    temp
}

fn path_of(temp: &tempfile::TempDir) -> String {
    temp.path().to_str().expect("utf8").to_owned()
}

#[test]
fn grants_are_normalized_deduplicated_and_persisted() {
    let state = tempfile::tempdir().expect("state");
    let session = Session::open(MacPlatform::new(), state.path());
    let (first, view) = session.add_grant("/Users/example//Projects/./").expect("grant");
    let (second, _) = session.add_grant("/Users/example/Projects").expect("grant");
    assert_eq!(first, second);
    assert_eq!(view.grants.len(), 1);
    assert_eq!(view.grants[0].path, "/Users/example/Projects");
    assert_eq!(view.activity[0].kind, "grantAdded");
    assert!(view.can_persist);
    assert_eq!(session.add_grant("relative"), Err(SessionError::InvalidPath));
    drop(session);
    let reopened = Session::open(MacPlatform::new(), state.path());
    let view = reopened.view().expect("view");
    assert_eq!(view.grants.len(), 1);
    assert_eq!(view.grants[0].id, first);
    assert!(view.scanned_grant_ids.is_empty());
}

#[test]
fn accepted_scan_feeds_a_non_executable_plan_with_exclusions() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    let mut ticks = 0;
    let outcome = session.scan(grant, &mut |_| ticks += 1).expect("scan");
    assert!(outcome.accepted);
    assert!(outcome.snapshot.is_complete());
    assert!(ticks >= 1);
    let view = session.view().expect("view");
    assert_eq!(view.activity[0].kind, "scanFinished");
    assert!(view.activity[0].summary.starts_with("Scan finished. Visited "));
    assert_eq!(view.scanned_grant_ids, vec![grant]);
    assert_eq!(view.scanning_grant_id, None);
    let plan = session.plan(grant).expect("plan");
    assert_eq!(plan.executable_count, 0);
    assert!(
        plan.findings
            .iter()
            .any(|finding| finding.relative_path == "node_modules")
    );
    session.add_exclusion(grant, "node_modules").expect("exclude");
    session
        .add_exclusion(grant, "node_modules")
        .expect("exclude twice");
    let view = session.view().expect("view");
    assert_eq!(view.exclusions.len(), 1);
    let plan = session.plan(grant).expect("plan");
    assert_eq!(plan.excluded_count, 1);
    assert!(
        !plan
            .findings
            .iter()
            .any(|finding| finding.relative_path == "node_modules")
    );
    assert!(
        plan.findings
            .iter()
            .all(|finding| finding.state != LifecycleState::VerifiedDisposable)
    );
    session.add_exclusion(grant, "").expect("root exclusion");
    assert!(
        session
            .view()
            .expect("view")
            .exclusions
            .iter()
            .any(|exclusion| exclusion.relative_path == ".")
    );
    let exclusion = session.view().expect("view").exclusions[0].id;
    session.remove_exclusion(exclusion).expect("remove");
    assert_eq!(
        session.remove_exclusion(exclusion),
        Err(SessionError::UnknownExclusion)
    );
    assert_eq!(
        session.add_exclusion(999_999, "x"),
        Err(SessionError::UnknownGrant)
    );
}

#[test]
fn cancelled_scan_is_not_kept() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(Slow(Duration::from_millis(30)), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    let outcome = thread::scope(|scope| {
        let handle = scope.spawn(|| session.scan(grant, &mut |_| {}));
        thread::sleep(Duration::from_millis(80));
        let view = session.view().expect("view");
        assert_eq!(view.scanning_grant_id, Some(grant));
        let view = session.cancel_scan().expect("cancel");
        assert_eq!(view.scanning_grant_id, None);
        handle.join().expect("join").expect("scan")
    });
    assert!(!outcome.accepted);
    assert!(outcome.snapshot.was_cancelled());
    let view = session.view().expect("view");
    assert!(view.scanned_grant_ids.is_empty());
    assert_eq!(
        view.activity[0].summary,
        "Scan cancelled before a new result was kept."
    );
    assert!(session.snapshot(grant).expect("snapshot").is_none());
}

#[test]
fn revoking_during_a_scan_discards_the_result_and_exclusions() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(Slow(Duration::from_millis(30)), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    session.add_exclusion(grant, "node_modules").expect("exclude");
    let outcome = thread::scope(|scope| {
        let handle = scope.spawn(|| session.scan(grant, &mut |_| {}));
        thread::sleep(Duration::from_millis(80));
        session.revoke_grant(grant).expect("revoke");
        handle.join().expect("join").expect("scan")
    });
    assert!(!outcome.accepted);
    let view = session.view().expect("view");
    assert!(view.grants.is_empty());
    assert!(view.exclusions.is_empty());
    assert_eq!(view.activity[0].kind, "grantRevoked");
    assert_eq!(session.plan(grant), Err(SessionError::UnknownGrant));
    assert_eq!(session.revoke_grant(grant), Err(SessionError::UnknownGrant));
}

#[test]
fn starting_a_new_scan_supersedes_the_previous_one() {
    let state = tempfile::tempdir().expect("state");
    let first_tree = workspace();
    let second_tree = workspace();
    let session = Session::open(Slow(Duration::from_millis(20)), state.path());
    let (first, _) = session.add_grant(&path_of(&first_tree)).expect("grant");
    let (second, _) = session.add_grant(&path_of(&second_tree)).expect("grant");
    let (old, new) = thread::scope(|scope| {
        let old = scope.spawn(|| session.scan(first, &mut |_| {}));
        thread::sleep(Duration::from_millis(60));
        let new = session.scan(second, &mut |_| {}).expect("second scan");
        (old.join().expect("join").expect("first scan"), new)
    });
    assert!(!old.accepted);
    assert!(new.accepted);
    assert_eq!(session.view().expect("view").scanned_grant_ids, vec![second]);
}

#[test]
fn failed_save_switches_to_memory_and_says_so() {
    let state = tempfile::tempdir().expect("state");
    let directory = state.path().join("Custos");
    let session = Session::open(MacPlatform::new(), &directory);
    session.add_grant("/first").expect("grant");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).expect("chmod");
    let result = session.add_grant("/second");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).expect("restore");
    let (_, view) = result.expect("grant in memory");
    assert!(!view.can_persist);
    assert!(
        view.blocking_error
            .as_deref()
            .unwrap_or("")
            .contains("could not save settings")
    );
    assert_eq!(view.grants.len(), 2);
    drop(session);
    let reopened = Session::open(MacPlatform::new(), &directory);
    let paths: Vec<String> = reopened
        .view()
        .expect("view")
        .grants
        .into_iter()
        .map(|grant| grant.path)
        .collect();
    assert_eq!(paths, vec!["/first".to_owned()]);
}

#[test]
fn refused_store_still_allows_scanning_in_memory() {
    let state = tempfile::tempdir().expect("state");
    let real = state.path().join("real");
    fs::create_dir(&real).expect("mkdir");
    let linked = state.path().join("linked");
    symlink(&real, &linked).expect("symlink");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), &linked);
    let view = session.view().expect("view");
    assert!(!view.can_persist);
    let message = view.blocking_error.expect("blocking error");
    assert!(message.contains("symbolic link"));
    assert!(message.contains("nothing will be saved"));
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    assert!(session.scan(grant, &mut |_| {}).expect("scan").accepted);
    assert!(fs::read_dir(&real).expect("read").next().is_none());
}

#[test]
fn clearing_activity_keeps_grants() {
    let state = tempfile::tempdir().expect("state");
    let session = Session::open(MacPlatform::new(), state.path());
    session.add_grant("/kept").expect("grant");
    let view = session.clear_activity().expect("clear");
    assert!(view.activity.is_empty());
    assert_eq!(view.grants.len(), 1);
}

#[test]
fn cancel_between_begin_and_run_always_wins() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    let ticket = session.begin_scan(grant).expect("begin");
    assert_eq!(session.view().expect("view").scanning_grant_id, Some(grant));
    session.cancel_scan().expect("cancel");
    let outcome = session.run_scan(ticket, &mut |_| {}).expect("run");
    assert!(!outcome.accepted);
    assert!(outcome.snapshot.was_cancelled());
    assert_eq!(outcome.snapshot.visited_entries, 1);
    let view = session.view().expect("view");
    assert!(view.scanned_grant_ids.is_empty());
    assert_eq!(
        view.activity[0].summary,
        "Scan cancelled before a new result was kept."
    );
}

#[test]
fn a_superseded_ticket_cannot_be_run_or_accepted() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    let first = session.begin_scan(grant).expect("first");
    let second = session.begin_scan(grant).expect("second");
    assert_ne!(first, second);
    let stale = session.run_scan(first, &mut |_| {}).expect("stale run");
    assert!(!stale.accepted);
    assert!(stale.snapshot.was_cancelled());
    let fresh = session.run_scan(second, &mut |_| {}).expect("fresh run");
    assert!(fresh.accepted);
    assert!(fresh.snapshot.is_complete());
}

fn kinds(plan: &custos_core::CleanupPlan) -> Vec<FindingKind> {
    plan.findings.iter().map(|finding| finding.kind).collect()
}

#[test]
fn class_exclusions_are_scoped_persistent_and_reversible() {
    let state = tempfile::tempdir().expect("state");
    let first_tree = workspace();
    let second_tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path());
    let (first, _) = session.add_grant(&path_of(&first_tree)).expect("grant");
    let (second, _) = session.add_grant(&path_of(&second_tree)).expect("grant");
    assert!(session.scan(first, &mut |_| {}).expect("scan").accepted);
    assert!(session.scan(second, &mut |_| {}).expect("scan").accepted);
    let inventory_before = session.snapshot(first).expect("snapshot").expect("kept");

    let view = session
        .add_class_exclusion(Some(first), "credentialFile")
        .expect("scoped");
    assert_eq!(view.class_exclusions.len(), 1);
    assert_eq!(view.class_exclusions[0].grant_id, Some(first));
    session
        .add_class_exclusion(Some(first), "credentialFile")
        .expect("scoped twice");
    assert_eq!(session.view().expect("view").class_exclusions.len(), 1);
    let first_plan = session.plan(first).expect("plan");
    assert!(!kinds(&first_plan).contains(&FindingKind::CredentialFile));
    assert_eq!(first_plan.excluded_by_class, 1);
    assert_eq!(first_plan.excluded_by_path, 0);
    let second_plan = session.plan(second).expect("plan");
    assert!(kinds(&second_plan).contains(&FindingKind::CredentialFile));
    assert_eq!(second_plan.excluded_count, 0);
    let inventory_after = session.snapshot(first).expect("snapshot").expect("kept");
    assert_eq!(inventory_after, inventory_before);
    assert!(
        inventory_after
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::CredentialFile
                && finding.state == LifecycleState::Retained)
    );

    session
        .add_class_exclusion(None, "packageOrBuildDirectory")
        .expect("all folders");
    for grant in [first, second] {
        assert!(!kinds(&session.plan(grant).expect("plan")).contains(&FindingKind::PackageOrBuildDirectory));
    }
    session.add_exclusion(first, ".git").expect("path");
    let combined = session.plan(first).expect("plan");
    assert_eq!(combined.excluded_by_path, 1);
    assert_eq!(combined.excluded_by_class, 2);
    assert_eq!(
        combined.excluded_count + combined.findings.len() as u64,
        inventory_after.findings.len() as u64
    );
    assert!(
        combined
            .findings
            .iter()
            .all(|finding| !finding.action.is_executable())
    );

    assert_eq!(
        session.add_class_exclusion(Some(first), "futureKind"),
        Err(SessionError::UnknownClass)
    );
    assert_eq!(
        session.add_class_exclusion(None, "CredentialFile"),
        Err(SessionError::UnknownClass)
    );
    assert_eq!(
        session.add_class_exclusion(Some(999_999), "credentialFile"),
        Err(SessionError::UnknownGrant)
    );

    drop(session);
    let reopened = Session::open(MacPlatform::new(), state.path());
    let view = reopened.view().expect("view");
    assert_eq!(view.class_exclusions.len(), 2);
    assert!(reopened.scan(first, &mut |_| {}).expect("rescan").accepted);
    let after_reopen = reopened.plan(first).expect("plan");
    assert!(!kinds(&after_reopen).contains(&FindingKind::CredentialFile));
    assert!(!kinds(&after_reopen).contains(&FindingKind::PackageOrBuildDirectory));

    let scoped = view
        .class_exclusions
        .iter()
        .find(|exclusion| exclusion.grant_id == Some(first))
        .expect("scoped")
        .id;
    reopened.remove_class_exclusion(scoped).expect("remove");
    assert!(kinds(&reopened.plan(first).expect("plan")).contains(&FindingKind::CredentialFile));
    assert_eq!(
        reopened.remove_class_exclusion(scoped),
        Err(SessionError::UnknownExclusion)
    );
    reopened
        .add_class_exclusion(Some(first), "databaseFile")
        .expect("scoped again");
    let view = reopened.revoke_grant(first).expect("revoke");
    assert_eq!(view.class_exclusions.len(), 1);
    assert_eq!(view.class_exclusions[0].grant_id, None);
    assert_eq!(view.class_exclusions[0].kind, "packageOrBuildDirectory");
}

#[test]
fn a_stored_class_this_build_does_not_know_is_kept_and_hides_nothing() {
    let folder = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), folder.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    session.scan(grant, &mut |_| {}).expect("scan");
    let before = kinds(&session.plan(grant).expect("plan"));
    drop(session);

    let OpenOutcome::Ready {
        mut store, mut state, ..
    } = Store::open(folder.path(), 0)
    else {
        panic!("settings unavailable");
    };
    let future = state.allocate_id();
    state.class_exclusions.push(ClassExclusion {
        id: future,
        grant_id: Some(grant),
        kind: "futureKind".to_owned(),
    });
    store.save(&state).expect("save");
    drop(store);

    let session = Session::open(MacPlatform::new(), folder.path());
    assert!(session.scan(grant, &mut |_| {}).expect("rescan").accepted);
    let plan = session.plan(grant).expect("plan");
    assert_eq!(plan.excluded_by_class, 0);
    assert_eq!(kinds(&plan), before);
    session
        .add_class_exclusion(Some(grant), "databaseFile")
        .expect("known class");
    drop(session);

    let reopened = Session::open(MacPlatform::new(), folder.path());
    let view = reopened.view().expect("view");
    assert!(
        view.class_exclusions
            .iter()
            .any(|exclusion| exclusion.id == future && exclusion.kind == "futureKind")
    );
    assert!(
        view.class_exclusions
            .iter()
            .any(|exclusion| exclusion.id != future && exclusion.kind == "databaseFile")
    );
    let view = reopened
        .remove_class_exclusion(future)
        .expect("an unrecognized class can still be removed");
    assert!(
        view.class_exclusions
            .iter()
            .all(|exclusion| exclusion.id != future)
    );
}

#[test]
fn exclusion_changes_recalculate_from_the_kept_snapshot_without_rescanning() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    session.scan(grant, &mut |_| {}).expect("scan");
    let first = session.plan(grant).expect("plan");
    let snapshot_id = first.preview.snapshot_id.expect("snapshot id");
    assert_eq!(first.preview.validity, PreviewValidity::Current);
    assert_eq!(first.preview.coverage, SnapshotCoverage::Complete);
    assert!(first.preview.has_reason("freshness.not-watched"));
    assert!(!first.preview.execution_eligible);
    assert_eq!(
        first.preview.execution_reason.code,
        "execution.revalidation-required"
    );
    let scans_recorded = |session: &Session<MacPlatform>| {
        session
            .view()
            .expect("view")
            .activity
            .iter()
            .filter(|event| event.kind == "scanFinished")
            .count()
    };
    assert_eq!(scans_recorded(&session), 1);

    let revision = session.view().expect("view").preview_revision;
    assert_eq!(first.preview.preview_revision, revision);
    session.plan(grant).expect("plan again");
    session.view().expect("view");
    session.clear_activity().expect("clear");
    assert_eq!(session.view().expect("view").preview_revision, revision);

    let view = session.add_exclusion(grant, "node_modules").expect("exclude");
    assert!(view.preview_revision > revision);
    let excluded = session.plan(grant).expect("plan");
    assert_eq!(excluded.preview.snapshot_id, Some(snapshot_id));
    assert_eq!(excluded.preview.preview_revision, view.preview_revision);
    assert_eq!(excluded.excluded_by_path, 1);
    let view = session
        .add_class_exclusion(Some(grant), "credentialFile")
        .expect("class");
    let reclassed = session.plan(grant).expect("plan");
    assert_eq!(reclassed.preview.snapshot_id, Some(snapshot_id));
    assert_eq!(reclassed.preview.preview_revision, view.preview_revision);
    assert_eq!(reclassed.excluded_by_class, 1);
    let unchanged = session
        .add_exclusion(grant, "node_modules")
        .expect("same exclusion");
    assert_eq!(unchanged.preview_revision, view.preview_revision);
    assert_eq!(scans_recorded(&session), 0);

    session.scan(grant, &mut |_| {}).expect("rescan");
    let replaced = session.plan(grant).expect("plan");
    let new_id = replaced.preview.snapshot_id.expect("snapshot id");
    assert!(new_id > snapshot_id);
    assert!(replaced.preview.preview_revision > view.preview_revision);
    assert_eq!(replaced.excluded_by_path, 1);
    assert_eq!(replaced.excluded_by_class, 1);
}

#[test]
fn preview_is_outdated_when_the_root_is_locked_replaced_or_removed() {
    let state = tempfile::tempdir().expect("state");
    let holder = tempfile::tempdir().expect("holder");
    let root = holder.path().join("root");
    write(&root.join(".env"), "x");
    write(&root.join("node_modules/pkg/index.js"), "x");
    let path = root.to_str().expect("utf8").to_owned();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path).expect("grant");
    session.scan(grant, &mut |_| {}).expect("scan");
    assert_eq!(
        session.plan(grant).expect("plan").preview.validity,
        PreviewValidity::Current
    );

    let original = fs::metadata(&root).expect("metadata").permissions().mode() & 0o7777;
    fs::set_permissions(&root, fs::Permissions::from_mode(0o500)).expect("lock");
    let locked = session.plan(grant).expect("plan");
    fs::set_permissions(&root, fs::Permissions::from_mode(original)).expect("restore");
    assert_eq!(locked.preview.validity, PreviewValidity::Outdated);
    assert!(locked.preview.has_reason("freshness.root-permissions-changed"));
    assert_eq!(
        session.plan(grant).expect("plan").preview.validity,
        PreviewValidity::Current
    );

    fs::rename(&root, holder.path().join("moved")).expect("move away");
    fs::create_dir(&root).expect("replacement");
    let replaced = session.plan(grant).expect("plan");
    assert_eq!(replaced.preview.validity, PreviewValidity::Outdated);
    assert!(replaced.preview.has_reason("freshness.root-changed"));
    assert!(!replaced.findings.is_empty());

    fs::remove_dir(&root).expect("remove replacement");
    let missing = session.plan(grant).expect("plan");
    assert_eq!(missing.preview.validity, PreviewValidity::Outdated);
    assert!(missing.preview.has_reason("freshness.root-unavailable"));

    session.scan(grant, &mut |_| {}).expect("scan missing root");
    let empty = session.plan(grant).expect("plan");
    assert_eq!(empty.preview.coverage, SnapshotCoverage::Partial);
    assert_eq!(empty.preview.validity, PreviewValidity::Current);
    assert!(empty.findings.is_empty());
    fs::create_dir(&root).expect("recreate");
    let returned = session.plan(grant).expect("plan");
    assert_eq!(returned.preview.validity, PreviewValidity::Outdated);
    assert!(returned.preview.has_reason("freshness.root-available"));
}

#[test]
fn agent_activity_changes_outdate_previews_that_hold_agent_files() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    write(&tree.path().join(".claude/settings.json"), "x");
    let processes = Observed::new();
    let session = Session::open(processes.clone(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    session.scan(grant, &mut |_| {}).expect("scan");
    let before = session.plan(grant).expect("plan");
    assert!(kinds(&before).contains(&FindingKind::ClaudeDirectory));
    assert_eq!(before.preview.validity, PreviewValidity::Current);
    let revision = session.view().expect("view").preview_revision;
    processes.set(ProcessObservation {
        claude_name_observed: true,
        ..ProcessObservation::default()
    });
    let after = session.plan(grant).expect("plan");
    assert_eq!(after.preview.validity, PreviewValidity::Outdated);
    assert!(after.preview.has_reason("freshness.activity-changed"));
    assert_eq!(after.preview.preview_revision, revision);
    session.scan(grant, &mut |_| {}).expect("rescan");
    let rescanned = session.plan(grant).expect("plan");
    assert_eq!(rescanned.preview.validity, PreviewValidity::Current);
    assert!(
        rescanned
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::ClaudeDirectory
                && finding.state == LifecycleState::ActiveHold)
    );
}

#[test]
fn revoking_invalidates_the_preview_at_once() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    session.scan(grant, &mut |_| {}).expect("scan");
    let revision = session.plan(grant).expect("plan").preview.preview_revision;
    let view = session.revoke_grant(grant).expect("revoke");
    assert!(view.preview_revision > revision);
    assert_eq!(session.plan(grant), Err(SessionError::UnknownGrant));
    assert!(session.snapshot(grant).expect("snapshot").is_none());
}

#[test]
fn a_scan_that_hits_its_budget_is_partial_not_complete() {
    let state = tempfile::tempdir().expect("state");
    let tree = workspace();
    let session = Session::open(MacPlatform::new(), state.path()).with_budget(ScanBudget::new(5, 16, 2));
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    session.scan(grant, &mut |_| {}).expect("scan");
    let plan = session.plan(grant).expect("plan");
    assert_eq!(plan.preview.coverage, SnapshotCoverage::Partial);
    assert!(plan.preview.has_reason("freshness.partial"));
    assert!(!plan.preview.execution_eligible);
}

fn touch_mtime(path: &Path, stamp: &str) {
    let status = std::process::Command::new("/usr/bin/touch")
        .args(["-t", stamp])
        .arg(path)
        .status()
        .expect("touch");
    assert!(status.success(), "touch -t {stamp}");
}

fn go_cache_tree() -> tempfile::TempDir {
    let temp = tempfile::tempdir().expect("go cache");
    let cache = temp.path().join("go-build");
    fs::create_dir_all(&cache).expect("cache");
    write(&cache.join("README"), "Go build cache");
    write(&cache.join("trim.txt"), "0");
    write(&cache.join("log.txt"), "");
    for index in 0u8..=255 {
        fs::create_dir_all(cache.join(format!("{index:02x}"))).expect("hex");
    }
    let old_name = format!("{}-a", "b".repeat(64));
    let old_path = cache.join("ab").join(&old_name);
    write(&old_path, "old-cache-bytes");
    touch_mtime(&old_path, "202001010000");
    temp
}

#[test]
fn go_trim_entry_moves_into_custody_and_restores() {
    let state = tempfile::tempdir().expect("state");
    let tree = go_cache_tree();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    assert!(session.scan(grant, &mut |_| {}).expect("scan").accepted);
    let plan = session.plan(grant).expect("plan");
    assert!(plan.executable_count >= 1);
    let finding = plan
        .findings
        .iter()
        .find(|finding| finding.kind == FindingKind::GoBuildCacheEntry)
        .expect("go finding")
        .clone();
    assert_eq!(finding.state, LifecycleState::VerifiedDisposable);
    assert!(finding.action.is_executable());
    let source = tree.path().join(&finding.relative_path);
    assert!(source.is_file());

    let moved = session
        .move_finding(grant, &finding.id)
        .expect("move");
    assert_eq!(moved.status, MutationStatus::Moved);
    let item_id = moved.custody_item_id.expect("item");
    assert!(!source.exists());
    let journal = custos_store::CustodyJournal::open_or_create(&state.path().join("custody-journal"))
        .expect("journal");
    let record = journal.get(item_id).expect("get").expect("row");
    assert_eq!(record.state, CustodyState::CustodyConfirmed);
    assert!(Path::new(&record.custody_parent).join(&record.custody_name).is_file());

    let restored = session.restore_custody(item_id).expect("restore");
    assert_eq!(restored.status, MutationStatus::Restored);
    assert!(source.is_file());
    assert_eq!(fs::read_to_string(&source).expect("read"), "old-cache-bytes");
}

#[test]
fn replaced_go_entry_is_skipped_before_rename() {
    let state = tempfile::tempdir().expect("state");
    let tree = go_cache_tree();
    let session = Session::open(MacPlatform::new(), state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    assert!(session.scan(grant, &mut |_| {}).expect("scan").accepted);
    let finding = session
        .plan(grant)
        .expect("plan")
        .findings
        .into_iter()
        .find(|finding| finding.kind == FindingKind::GoBuildCacheEntry)
        .expect("go finding");
    let source = tree.path().join(&finding.relative_path);
    fs::remove_file(&source).expect("remove");
    fs::write(&source, "replaced-after-scan").expect("replace");
    let outcome = session.move_finding(grant, &finding.id).expect("move");
    assert_eq!(outcome.status, MutationStatus::Skipped);
    assert!(source.is_file());
    assert_eq!(fs::read_to_string(&source).expect("read"), "replaced-after-scan");
}

struct HomebrewAged {
    inner: MacPlatform,
    aged_paths: Vec<String>,
    now_secs: i64,
}

impl ScanPlatform for HomebrewAged {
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

fn homebrew_cache_tree() -> tempfile::TempDir {
    let temp = tempfile::tempdir().expect("homebrew cache");
    let cache = temp.path().join("Library/Caches/Homebrew");
    fs::create_dir_all(cache.join("downloads")).expect("downloads");
    fs::create_dir_all(cache.join("Cask")).expect("cask");
    write(&cache.join("wget--1.21.4"), "old-bottle-bytes");
    write(&cache.join("curl--8.0.0"), "recent-bottle");
    write(&cache.join("Cask/app--1.0.dmg"), "old-cask");
    write(&cache.join(".cleaned"), "0");
    temp
}

#[test]
fn homebrew_prune_entry_moves_into_custody_and_restores() {
    let state = tempfile::tempdir().expect("state");
    let tree = homebrew_cache_tree();
    let now_secs = 1_700_000_000i64;
    let platform = HomebrewAged {
        inner: MacPlatform::new(),
        aged_paths: vec![
            "Library/Caches/Homebrew/wget--1.21.4".to_owned(),
            "Library/Caches/Homebrew/Cask/app--1.0.dmg".to_owned(),
            "Library/Caches/Homebrew/.cleaned".to_owned(),
        ],
        now_secs,
    };
    let session = Session::open(platform, state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    assert!(session.scan(grant, &mut |_| {}).expect("scan").accepted);
    let plan = session.plan(grant).expect("plan");
    assert!(plan.executable_count >= 1);
    let finding = plan
        .findings
        .iter()
        .find(|finding| {
            finding.kind == FindingKind::HomebrewCachePruneEntry
                && finding.relative_path == "Library/Caches/Homebrew/wget--1.21.4"
        })
        .expect("homebrew finding")
        .clone();
    assert_eq!(finding.state, LifecycleState::VerifiedDisposable);
    assert!(finding.action.is_executable());
    let source = tree.path().join(&finding.relative_path);
    assert!(source.is_file());

    let moved = session.move_finding(grant, &finding.id).expect("move");
    assert_eq!(moved.status, MutationStatus::Moved);
    let item_id = moved.custody_item_id.expect("item");
    assert!(!source.exists());
    let journal = custos_store::CustodyJournal::open_or_create(&state.path().join("custody-journal"))
        .expect("journal");
    let record = journal.get(item_id).expect("get").expect("row");
    assert_eq!(record.state, CustodyState::CustodyConfirmed);
    assert!(Path::new(&record.custody_parent).join(&record.custody_name).is_file());

    let restored = session.restore_custody(item_id).expect("restore");
    assert_eq!(restored.status, MutationStatus::Restored);
    assert!(source.is_file());
    assert_eq!(fs::read_to_string(&source).expect("read"), "old-bottle-bytes");
}

#[test]
fn replaced_homebrew_entry_is_skipped_before_rename() {
    let state = tempfile::tempdir().expect("state");
    let tree = homebrew_cache_tree();
    let now_secs = 1_700_000_000i64;
    let platform = HomebrewAged {
        inner: MacPlatform::new(),
        aged_paths: vec![
            "Library/Caches/Homebrew/wget--1.21.4".to_owned(),
            "Library/Caches/Homebrew/Cask/app--1.0.dmg".to_owned(),
        ],
        now_secs,
    };
    let session = Session::open(platform, state.path());
    let (grant, _) = session.add_grant(&path_of(&tree)).expect("grant");
    assert!(session.scan(grant, &mut |_| {}).expect("scan").accepted);
    let finding = session
        .plan(grant)
        .expect("plan")
        .findings
        .into_iter()
        .find(|finding| {
            finding.kind == FindingKind::HomebrewCachePruneEntry
                && finding.relative_path == "Library/Caches/Homebrew/wget--1.21.4"
        })
        .expect("homebrew finding");
    let source = tree.path().join(&finding.relative_path);
    fs::remove_file(&source).expect("remove");
    fs::write(&source, "replaced-after-scan").expect("replace");
    let outcome = session.move_finding(grant, &finding.id).expect("move");
    assert_eq!(outcome.status, MutationStatus::Skipped);
    assert!(source.is_file());
    assert_eq!(fs::read_to_string(&source).expect("read"), "replaced-after-scan");
}
