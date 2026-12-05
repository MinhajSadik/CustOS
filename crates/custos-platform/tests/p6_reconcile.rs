#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::os::fd::AsFd;
use std::time::{SystemTime, UNIX_EPOCH};

use custos_platform::{
    move_to_custody, open_fixture_directory, reconcile_interrupted_move, write_fixture_file,
};
use custos_store::{CustodyJournal, CustodyState, ReconcileDecision};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn setup() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let temp = tempfile::tempdir().expect("temp");
    let source = temp.path().join("source");
    let custody = temp.path().join("custody");
    fs::create_dir_all(&source).expect("source");
    fs::create_dir_all(&custody).expect("custody");
    (temp, source, custody)
}

#[test]
fn crash_after_plan_keeps_source_only_copy() {
    let (temp, source, custody) = setup();
    let fingerprint = write_fixture_file(&source, "item.bin", b"only-copy").expect("write");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let record = journal.get(id).expect("get").expect("row");
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert_eq!(decision, ReconcileDecision::Keep(CustodyState::Planned));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert!(source.join("item.bin").exists());
    assert!(!custody.join("held.bin").exists());
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::Planned
    );
}

#[test]
fn crash_after_intent_before_rename_retries_as_planned() {
    let (temp, source, custody) = setup();
    let fingerprint = write_fixture_file(&source, "item.bin", b"only-copy").expect("write");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let record = journal.get(id).expect("get").expect("row");
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert_eq!(decision, ReconcileDecision::Keep(CustodyState::Planned));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert!(source.join("item.bin").exists());
    assert_eq!(
        std::fs::read(source.join("item.bin")).expect("read"),
        b"only-copy"
    );
}

#[test]
fn crash_after_rename_before_confirm_advances_to_custody() {
    let (temp, source, custody) = setup();
    let fingerprint = write_fixture_file(&source, "item.bin", b"only-copy").expect("write");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let moved = move_to_custody(
        source_fd.as_fd(),
        "item.bin",
        custody_fd.as_fd(),
        "held.bin",
        &fingerprint,
    )
    .expect("move");
    let record = journal.get(id).expect("get").expect("row");
    assert_eq!(record.state, CustodyState::IntentRecorded);
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert_eq!(decision, ReconcileDecision::ConfirmCustody);
    assert_eq!(found, Some(moved));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert!(!source.join("item.bin").exists());
    assert!(custody.join("held.bin").exists());
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::CustodyConfirmed
    );
}

#[test]
fn both_copies_are_kept_and_marked_unresolved() {
    let (temp, source, custody) = setup();
    let fingerprint = write_fixture_file(&source, "item.bin", b"shared").expect("write");
    fs::hard_link(source.join("item.bin"), custody.join("held.bin")).expect("hard link");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let record = journal.get(id).expect("get").expect("row");
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert!(matches!(decision, ReconcileDecision::Unresolved(_)));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert!(source.join("item.bin").exists());
    assert!(custody.join("held.bin").exists());
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::Unresolved
    );
}

#[test]
fn neither_copy_is_marked_unresolved_without_inventing_bytes() {
    let (temp, source, custody) = setup();
    let fingerprint = write_fixture_file(&source, "item.bin", b"gone").expect("write");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    fs::remove_file(source.join("item.bin")).expect("remove");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let record = journal.get(id).expect("get").expect("row");
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert!(matches!(decision, ReconcileDecision::Unresolved(_)));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert!(!source.join("item.bin").exists());
    assert!(!custody.join("held.bin").exists());
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::Unresolved
    );
}

#[test]
fn identity_mismatch_after_intent_is_skipped() {
    let (temp, source, custody) = setup();
    let planned = write_fixture_file(&source, "item.bin", b"original").expect("write");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            planned,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    fs::remove_file(source.join("item.bin")).expect("remove");
    write_fixture_file(&source, "item.bin", b"replaced").expect("rewrite");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let record = journal.get(id).expect("get").expect("row");
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert!(matches!(decision, ReconcileDecision::Skip(_)));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert_eq!(
        std::fs::read(source.join("item.bin")).expect("read"),
        b"replaced"
    );
    assert!(!custody.join("held.bin").exists());
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::Skipped
    );
}

#[test]
fn confirmed_custody_survives_reconcile() {
    let (temp, source, custody) = setup();
    let fingerprint = write_fixture_file(&source, "item.bin", b"held").expect("write");
    let mut journal = CustodyJournal::create_disposable(temp.path()).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "item.bin",
            custody.to_str().expect("utf8"),
            "held.bin",
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let moved = move_to_custody(
        source_fd.as_fd(),
        "item.bin",
        custody_fd.as_fd(),
        "held.bin",
        &fingerprint,
    )
    .expect("move");
    journal.confirm_custody(id, moved, now_ms()).expect("confirm");
    let record = journal.get(id).expect("get").expect("row");
    let (decision, found) =
        reconcile_interrupted_move(&record, source_fd.as_fd(), custody_fd.as_fd()).expect("reconcile");
    assert_eq!(decision, ReconcileDecision::Keep(CustodyState::CustodyConfirmed));
    journal
        .apply_reconcile(id, decision, found, now_ms())
        .expect("apply");
    assert!(custody.join("held.bin").exists());
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::CustodyConfirmed
    );
}
