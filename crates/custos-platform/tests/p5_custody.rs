#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use custos_platform::{
    CustodyError, RestoreOutcome, fingerprint_at, move_to_custody, open_fixture_directory,
    restore_from_custody, write_fixture_file,
};
use custos_store::{CustodyJournal, CustodyState};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn touch_mtime(path: &Path, stamp: &str) {
    let status = Command::new("touch")
        .args(["-t", stamp])
        .arg(path)
        .status()
        .expect("touch");
    assert!(status.success(), "touch {path:?}");
}

#[test]
fn journaled_move_and_restore_on_generated_fixture() {
    let temp = tempfile::tempdir().expect("temp");
    let source = temp.path().join("source");
    let custody = temp.path().join("custody");
    let journal_dir = temp.path().join("journal");
    fs::create_dir_all(&source).expect("source");
    fs::create_dir_all(&custody).expect("custody");
    let fingerprint = write_fixture_file(&source, "cache.bin", b"fixture-bytes").expect("write");
    let mut journal = CustodyJournal::create_disposable(&journal_dir).expect("journal");
    let id = journal
        .plan(
            source.to_str().expect("utf8"),
            "cache.bin",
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
        "cache.bin",
        custody_fd.as_fd(),
        "held.bin",
        &fingerprint,
    )
    .expect("move");
    journal.confirm_custody(id, moved, now_ms()).expect("confirm");
    let record = journal.get(id).expect("get").expect("row");
    assert_eq!(record.state, CustodyState::CustodyConfirmed);
    let restored = restore_from_custody(
        custody_fd.as_fd(),
        "held.bin",
        source_fd.as_fd(),
        "cache.bin",
        &moved,
    )
    .expect("restore");
    match restored {
        RestoreOutcome::Restored(after) => {
            journal.mark_restored(id, now_ms()).expect("restored");
            assert_eq!(after.identity(), fingerprint.identity());
        }
        RestoreOutcome::OccupiedIdentical => panic!("unexpected occupied"),
    }
    assert_eq!(
        journal.get(id).expect("get").expect("row").state,
        CustodyState::Restored
    );
}

#[test]
fn replaced_entry_is_skipped_and_journaled() {
    let temp = tempfile::tempdir().expect("temp");
    let source = temp.path().join("source");
    let custody = temp.path().join("custody");
    let journal_dir = temp.path().join("journal");
    fs::create_dir_all(&source).expect("source");
    fs::create_dir_all(&custody).expect("custody");
    let planned = write_fixture_file(&source, "item.bin", b"original").expect("write");
    let mut journal = CustodyJournal::create_disposable(&journal_dir).expect("journal");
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
    write_fixture_file(&source, "item.bin", b"changed").expect("rewrite");
    let source_fd = open_fixture_directory(&source).expect("source");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let error = move_to_custody(
        source_fd.as_fd(),
        "item.bin",
        custody_fd.as_fd(),
        "held.bin",
        &planned,
    )
    .expect_err("skip");
    assert_eq!(error, CustodyError::IdentityChanged);
    journal
        .mark_skipped(id, &error.explanation(), now_ms())
        .expect("skip");
    let record = journal.get(id).expect("get").expect("row");
    assert_eq!(record.state, CustodyState::Skipped);
    assert!(record.reason.as_deref().is_some_and(|reason| reason.contains("changed")));
}

#[test]
fn go_build_succeeds_after_cache_entry_move() {
    let go = Command::new("go")
        .args(["version"])
        .output()
        .expect("go version");
    assert!(go.status.success(), "go must be installed");
    let version = String::from_utf8_lossy(&go.stdout);
    assert!(
        version.contains("go1.27.3"),
        "layout is pinned to Go 1.27.3, got {version}"
    );

    let temp = tempfile::tempdir().expect("temp");
    let cache: PathBuf = temp.path().join("go-build");
    let custody = temp.path().join("custody");
    let work = temp.path().join("src");
    let journal_dir = temp.path().join("journal");
    fs::create_dir_all(&custody).expect("custody");
    fs::create_dir_all(&work).expect("src");
    fs::write(
        work.join("go.mod"),
        "module custos.test/p5custody\n\ngo 1.27\n",
    )
    .expect("go.mod");
    fs::write(work.join("main.go"), "package main\nfunc main() {}\n")
        .expect("main.go");
    let status = Command::new("go")
        .args(["build", "-o", "out"])
        .current_dir(&work)
        .env("GOCACHE", &cache)
        .env("GOENV", "off")
        .env("GOPROXY", "off")
        .status()
        .expect("go build");
    assert!(status.success(), "initial go build");

    let mut target = None;
    for index in 0u8..=255 {
        let dir = cache.join(format!("{index:02x}"));
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.len() == 66 && (name.ends_with("-a") || name.ends_with("-d")) && entry.path().is_file()
            {
                let path = entry.path();
                touch_mtime(&path, "202001010000");
                target = Some((dir, name.into_owned()));
                break;
            }
        }
        if target.is_some() {
            break;
        }
    }
    let (parent, name) = target.expect("cache entry");
    let parent_fd = open_fixture_directory(&parent).expect("parent");
    let fingerprint = fingerprint_at(parent_fd.as_fd(), &name).expect("fingerprint");
    assert!(fingerprint.size <= 32 * 1024 * 1024);

    let mut journal = CustodyJournal::create_disposable(&journal_dir).expect("journal");
    let id = journal
        .plan(
            parent.to_str().expect("utf8"),
            &name,
            custody.to_str().expect("utf8"),
            &name,
            fingerprint,
            now_ms(),
        )
        .expect("plan");
    journal.record_intent(id, now_ms()).expect("intent");
    let custody_fd = open_fixture_directory(&custody).expect("custody");
    let moved = move_to_custody(
        parent_fd.as_fd(),
        &name,
        custody_fd.as_fd(),
        &name,
        &fingerprint,
    )
    .expect("move");
    journal.confirm_custody(id, moved, now_ms()).expect("confirm");
    assert!(!parent.join(&name).exists());
    assert!(custody.join(&name).exists());

    let status = Command::new("go")
        .args(["build", "-o", "out2"])
        .current_dir(&work)
        .env("GOCACHE", &cache)
        .env("GOENV", "off")
        .env("GOPROXY", "off")
        .status()
        .expect("go build after move");
    assert!(status.success(), "go build after custody move");
    assert!(work.join("out2").is_file());
}
