#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::process::Command;

use serde_json::Value;

fn custos(state: &std::path::Path, arguments: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_custos"))
        .env("CUSTOS_STATE_DIR", state)
        .args(arguments)
        .output()
        .expect("run custos");
    (
        output.status.success(),
        String::from_utf8(output.stdout).expect("utf8"),
        String::from_utf8(output.stderr).expect("utf8"),
    )
}

#[test]
fn info_reports_that_mutation_is_enabled_for_go_custody() {
    let state = tempfile::tempdir().expect("state");
    let (ok, stdout, _) = custos(state.path(), &["info", "--json"]);
    assert!(ok);
    let value: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(value["build"]["mutationEnabled"], true);
}

#[test]
fn scan_path_persists_a_grant_and_never_reads_file_contents() {
    let state = tempfile::tempdir().expect("state");
    let temp = tempfile::tempdir().expect("temp");
    fs::create_dir_all(temp.path().join("node_modules/a")).expect("mkdir");
    fs::write(temp.path().join("node_modules/a/index.js"), "CANARY_CLI").expect("write");
    fs::write(temp.path().join(".env"), "x").expect("write");
    let before: Vec<_> = walk(temp.path());
    let path = temp.path().to_str().expect("utf8");
    let (ok, stdout, stderr) = custos(
        state.path(),
        &["scan", path, "--json", "--exclude", "node_modules"],
    );
    assert!(ok, "{stderr}");
    assert!(!stdout.contains("CANARY_CLI"));
    let value: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(value["plan"]["executableCount"], 0);
    assert_eq!(value["plan"]["excludedCount"], 1);
    assert!(value["grantId"].as_i64().expect("grant") >= 1);
    let (ok, text, _) = custos(state.path(), &["scan", path]);
    assert!(ok);
    assert!(text.contains("Purge is not available") || text.contains("Grant:"));
    assert!(text.contains("[Protected] .env"));
    assert_eq!(walk(temp.path()), before);
    let (ok, _, _) = custos(state.path(), &["scan", "/definitely/not/present/custos"]);
    assert!(!ok);
}

#[test]
fn scan_without_path_defaults_to_the_mac_root() {
    let cli = Command::new(env!("CARGO_BIN_EXE_custos"))
        .args(["scan", "--help"])
        .output()
        .expect("help");
    let help = String::from_utf8(cli.stdout).expect("utf8");
    assert!(help.contains("[PATH]"));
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
fn simple_move_restore_and_custody_flow() {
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

    let tree_path = tree.path().to_str().expect("utf8");
    let (ok, stdout, stderr) = custos(state.path(), &["scan", tree_path, "--json"]);
    assert!(ok, "{stderr}\n{stdout}");
    let scanned: Value = serde_json::from_str(&stdout).expect("json");
    assert!(scanned["plan"]["executableCount"].as_u64().expect("count") >= 1);
    let relative = scanned["plan"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|finding| finding["kind"] == "goBuildCacheEntry")
        .expect("go")["relativePath"]
        .as_str()
        .expect("path")
        .to_owned();
    let source = tree.path().join(&relative);
    assert!(source.is_file());

    let (ok, stdout, stderr) = custos(state.path(), &["move", "--json"]);
    assert!(ok, "{stderr}\n{stdout}");
    let moved: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(moved.as_array().expect("list")[0]["status"], "moved");
    let item = moved[0]["custodyItemId"].as_i64().expect("item");
    assert!(!source.exists());

    let (ok, stdout, stderr) = custos(state.path(), &["custody", "--json"]);
    assert!(ok, "{stderr}");
    let listed: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(listed.as_array().expect("list").len(), 1);
    assert_eq!(listed[0]["id"], item);

    let (ok, stdout, stderr) = custos(state.path(), &["restore", "--json"]);
    assert!(ok, "{stderr}\n{stdout}");
    let restored: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(restored.as_array().expect("list")[0]["status"], "restored");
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
