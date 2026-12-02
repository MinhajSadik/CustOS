#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::thread;
use std::time::Duration;

use custos_core::{CoverageGap, DirectoryJob, HostFacts, LifecycleState, ProcessObservation, VolumeReading};
use custos_platform::{MacPlatform, MacRoot};
use custos_scan::{CancelToken, DirectoryPage, PreparedRoot, ScanPlatform};
use custos_session::{Session, SessionError};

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
