#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::process::Command;

use serde_json::Value;

fn custos(arguments: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_custos"))
        .args(arguments)
        .output()
        .expect("run custos");
    (
        output.status.success(),
        String::from_utf8(output.stdout).expect("utf8"),
    )
}

#[test]
fn info_reports_that_mutation_is_enabled_for_go_custody() {
    let (ok, stdout) = custos(&["info", "--json"]);
    assert!(ok);
    let value: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(value["build"]["mutationEnabled"], true);
}

#[test]
fn scan_prints_a_read_only_preview_and_never_changes_files() {
    let temp = tempfile::tempdir().expect("temp");
    fs::create_dir_all(temp.path().join("node_modules/a")).expect("mkdir");
    fs::write(temp.path().join("node_modules/a/index.js"), "CANARY_CLI").expect("write");
    fs::write(temp.path().join(".env"), "x").expect("write");
    let before: Vec<_> = walk(temp.path());
    let path = temp.path().to_str().expect("utf8");
    let (ok, stdout) = custos(&["scan", path, "--json", "--exclude", "node_modules"]);
    assert!(ok);
    assert!(!stdout.contains("CANARY_CLI"));
    let value: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(value["plan"]["executableCount"], 0);
    assert_eq!(value["plan"]["excludedCount"], 1);
    let (ok, text) = custos(&["scan", path]);
    assert!(ok);
    assert!(text.contains("Purge is not available"));
    assert!(text.contains("[Protected] .env"));
    assert_eq!(walk(temp.path()), before);
    let (ok, _) = custos(&["scan", "/definitely/not/present/custos"]);
    assert!(!ok);
}

fn touch_mtime(path: &std::path::Path, stamp: &str) {
    let status = std::process::Command::new("/usr/bin/touch")
        .args(["-t", stamp])
        .arg(path)
        .status()
        .expect("touch");
    assert!(status.success(), "touch -t {stamp}");
}

#[test]
fn move_restore_and_custody_list_work_on_a_temp_go_cache() {
    let state = tempfile::tempdir().expect("state");
    let tree = tempfile::tempdir().expect("tree");
    let cache = tree.path().join("go-build");
    fs::create_dir_all(&cache).expect("cache");
    fs::write(cache.join("README"), "Go build cache").expect("readme");
    fs::write(cache.join("trim.txt"), "0").expect("trim");
    fs::write(cache.join("log.txt"), "").expect("log");
    for index in 0u8..=255 {
        fs::create_dir_all(cache.join(format!("{index:02x}"))).expect("hex");
    }
    let old_name = format!("{}-a", "b".repeat(64));
    let old_path = cache.join("ab").join(&old_name);
    fs::write(&old_path, "old-cache-bytes").expect("entry");
    touch_mtime(&old_path, "202001010000");

    let state_path = state.path().to_str().expect("utf8");
    let tree_path = tree.path().to_str().expect("utf8");
    let session = custos_session::Session::open(custos_platform::native(), state.path());
    let (grant, _) = session.add_grant(tree_path).expect("grant");
    assert!(session.scan(grant, &mut |_| {}).expect("scan").accepted);
    let finding = session
        .plan(grant)
        .expect("plan")
        .findings
        .into_iter()
        .find(|finding| finding.kind == custos_core::FindingKind::GoBuildCacheEntry)
        .expect("go finding");
    let source = tree.path().join(&finding.relative_path);
    assert!(source.is_file());
    drop(session);

    let grant_text = grant.to_string();
    let (ok, stdout) = custos(&[
        "move",
        "--state-dir",
        state_path,
        "--grant",
        &grant_text,
        "--finding",
        &finding.id,
        "--json",
    ]);
    assert!(ok, "{stdout}");
    let moved: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(moved["status"], "moved");
    let item = moved["custodyItemId"].as_i64().expect("item");
    assert!(!source.exists());

    let (ok, stdout) = custos(&["custody", "--state-dir", state_path, "--json"]);
    assert!(ok, "{stdout}");
    let listed: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(listed.as_array().expect("list").len(), 1);
    assert_eq!(listed[0]["id"], item);

    let item_text = item.to_string();
    let (ok, stdout) = custos(&[
        "restore",
        "--state-dir",
        state_path,
        "--item",
        &item_text,
        "--json",
    ]);
    assert!(ok, "{stdout}");
    let restored: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(restored["status"], "restored");
    assert!(source.is_file());
}

fn walk(path: &std::path::Path) -> Vec<(String, u64)> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(path).expect("read") {
        let entry = entry.expect("entry");
        let metadata = entry.metadata().expect("metadata");
        entries.push((entry.path().display().to_string(), metadata.len()));
        if metadata.is_dir() {
            entries.extend(walk(&entry.path()));
        }
    }
    entries.sort();
    entries
}
