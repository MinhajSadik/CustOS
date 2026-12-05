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
