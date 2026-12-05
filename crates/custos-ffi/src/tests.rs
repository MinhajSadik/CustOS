use std::ffi::{CStr, CString, c_char, c_void};
use std::fs;
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

use super::*;

fn take(raw: *mut c_char) -> Value {
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    unsafe { custos_string_free(raw) };
    serde_json::from_str(&text).expect("json")
}

fn c(text: &str) -> CString {
    CString::new(text).expect("c string")
}

fn open(directory: &std::path::Path) -> *mut CustosSession {
    let path = c(directory.to_str().expect("utf8"));
    let mut session = ptr::null_mut();
    let mut json = ptr::null_mut();
    let status = unsafe { custos_session_open(path.as_ptr(), &raw mut session, &raw mut json) };
    assert_eq!(status, CustosStatus::Ok);
    let view = take(json);
    assert_eq!(view["canPersist"], true);
    assert!(!session.is_null());
    session
}

unsafe fn custos_session_scan(
    session: *const CustosSession,
    grant: i64,
    progress: CustosProgressFn,
    context: *mut c_void,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    let mut started = ptr::null_mut();
    let status = unsafe { custos_session_begin_scan(session, grant, &raw mut started) };
    if status != CustosStatus::Ok {
        unsafe { out_json.write(started) };
        return status;
    }
    let ticket = take(started)["ticket"]["generation"]
        .as_u64()
        .expect("generation");
    unsafe { custos_session_run_scan(session, grant, ticket, progress, context, out_json) }
}

unsafe extern "C" fn count_progress(context: *mut c_void, visited: u64) {
    let counter = unsafe { &*(context as *const AtomicU64) };
    counter.store(visited, Ordering::SeqCst);
}

#[test]
fn reports_version_build_info_and_host_facts() {
    assert_eq!(custos_abi_version(), CUSTOS_ABI_VERSION);
    let info = take(custos_build_info_json());
    assert_eq!(info["mutationEnabled"], true);
    assert_eq!(info["ruleVersion"], "custos.rules.v7");
    assert_eq!(info["maximumDirectoryWorkers"], 2);
    let capabilities = take(custos_capabilities_json());
    let names: Vec<&str> = capabilities
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|item| item["name"].as_str())
        .collect();
    assert!(names.contains(&"Symbolic-link containment"));
    let cleanup = capabilities
        .as_array()
        .expect("array")
        .iter()
        .find(|item| item["name"] == "Cleanup actions")
        .expect("cleanup");
    assert_eq!(cleanup["status"], "available");
    let host = take(custos_host_facts_json());
    assert!(
        host["operatingSystemVersion"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );
}

#[test]
fn null_and_invalid_arguments_are_rejected_without_crashing() {
    unsafe {
        custos_string_free(ptr::null_mut());
        custos_session_free(ptr::null_mut());
        let mut json = ptr::null_mut();
        let mut session = ptr::null_mut();
        assert_eq!(
            custos_session_open(ptr::null(), &raw mut session, &raw mut json),
            CustosStatus::Ok
        );
        let view = take(json);
        assert_eq!(view["canPersist"], false);
        assert!(
            view["blockingError"]
                .as_str()
                .unwrap_or("")
                .contains("nothing will be saved")
        );
        assert!(!session.is_null());
        custos_session_free(session);
        session = ptr::null_mut();
        let relative = c("relative/path");
        assert_eq!(
            custos_session_open(relative.as_ptr(), &raw mut session, &raw mut json),
            CustosStatus::InvalidArgument
        );
        take(json);
        assert_eq!(
            custos_session_open(relative.as_ptr(), ptr::null_mut(), &raw mut json),
            CustosStatus::InvalidArgument
        );
        take(json);
        assert_eq!(
            custos_session_view(ptr::null(), ptr::null_mut()),
            CustosStatus::InvalidArgument
        );
        assert_eq!(
            custos_session_view(ptr::null(), &raw mut json),
            CustosStatus::InvalidArgument
        );
        assert_eq!(take(json)["message"], "The session handle is missing.");

        let temp = tempfile::tempdir().expect("temp");
        let session = open(temp.path());
        let invalid_utf8: [u8; 4] = [0x2f, 0xff, 0xfe, 0x00];
        assert_eq!(
            custos_session_add_grant(session, invalid_utf8.as_ptr().cast(), &raw mut json),
            CustosStatus::InvalidArgument
        );
        assert!(take(json)["message"].as_str().unwrap_or("").contains("UTF-8"));
        assert_eq!(
            custos_session_add_grant(session, ptr::null(), &raw mut json),
            CustosStatus::InvalidArgument
        );
        take(json);
        assert_eq!(
            custos_session_revoke_grant(session, 42, &raw mut json),
            CustosStatus::NotFound
        );
        assert_eq!(take(json)["status"], "notFound");
        assert_eq!(
            custos_session_plan(session, 42, &raw mut json),
            CustosStatus::NotFound
        );
        take(json);
        custos_session_free(session);
    }
}

#[test]
fn full_flow_through_the_c_abi() {
    let state = tempfile::tempdir().expect("state");
    let tree = tempfile::tempdir().expect("tree");
    fs::create_dir_all(tree.path().join("node_modules/pkg")).expect("mkdir");
    fs::write(tree.path().join("node_modules/pkg/index.js"), "CANARY_BODY").expect("write");
    fs::write(tree.path().join(".env"), "secret").expect("write");
    for index in 0..600 {
        fs::write(tree.path().join(format!("f{index}")), "").expect("write");
    }
    unsafe {
        let session = open(state.path());
        let mut json = ptr::null_mut();
        let path = c(tree.path().to_str().expect("utf8"));
        assert_eq!(
            custos_session_add_grant(session, path.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let added = take(json);
        let grant = added["grantId"].as_i64().expect("grant id");
        assert_eq!(added["view"]["grants"][0]["id"], grant);

        let counter = AtomicU64::new(0);
        let status = custos_session_scan(
            session,
            grant,
            Some(count_progress),
            (&raw const counter).cast_mut().cast(),
            &raw mut json,
        );
        assert_eq!(status, CustosStatus::Ok);
        let raw_text = CStr::from_ptr(json).to_str().expect("utf8").to_owned();
        assert!(!raw_text.contains("CANARY_BODY"));
        let result = take(json);
        assert_eq!(result["outcome"]["accepted"], true);
        let visited = result["outcome"]["snapshot"]["visitedEntries"]
            .as_u64()
            .expect("visited");
        assert_eq!(counter.load(Ordering::SeqCst), visited);
        assert_eq!(result["view"]["scannedGrantIds"][0], grant);
        assert!(
            result["outcome"]["snapshot"]["gaps"]
                .as_array()
                .expect("gaps")
                .is_empty()
        );

        let node_modules = c("node_modules");
        assert_eq!(
            custos_session_add_exclusion(session, grant, node_modules.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let view = take(json);
        let exclusion = view["exclusions"][0]["id"].as_i64().expect("exclusion");

        assert_eq!(
            custos_session_plan(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        let plan = take(json);
        assert_eq!(plan["executableCount"], 0);
        assert!(plan["potentiallyReclaimableBytes"].is_null());
        assert_eq!(plan["excludedCount"], 1);
        assert!(
            plan["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .all(|finding| finding["action"]["kind"] == "unavailable")
        );

        assert_eq!(plan["preview"]["validity"], "current");
        assert_eq!(plan["preview"]["coverage"], "complete");
        assert_eq!(plan["preview"]["executionEligible"], false);
        let snapshot_id = plan["preview"]["snapshotId"].as_u64().expect("snapshot id");

        let credential = c("credentialFile");
        assert_eq!(
            custos_session_add_class_exclusion(session, grant, false, credential.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let view = take(json);
        assert_eq!(view["classExclusions"][0]["grantId"], grant);
        assert_eq!(view["classExclusions"][0]["kind"], "credentialFile");
        let class_exclusion = view["classExclusions"][0]["id"]
            .as_i64()
            .expect("class exclusion");
        let package = c("packageOrBuildDirectory");
        assert_eq!(
            custos_session_add_class_exclusion(session, 0, true, package.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        assert!(take(json)["classExclusions"][1]["grantId"].is_null());
        assert_eq!(
            custos_session_plan(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        let plan = take(json);
        assert_eq!(plan["preview"]["snapshotId"], snapshot_id);
        assert!(plan["excludedByClass"].as_u64().expect("by class") >= 1);
        assert!(
            plan["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .all(|finding| finding["kind"] != "credentialFile")
        );
        let unknown = c("kindFromANewerVersion");
        assert_eq!(
            custos_session_add_class_exclusion(session, grant, false, unknown.as_ptr(), &raw mut json),
            CustosStatus::InvalidArgument
        );
        assert_eq!(take(json)["status"], "invalidArgument");
        assert_eq!(
            custos_session_add_class_exclusion(session, grant, false, ptr::null(), &raw mut json),
            CustosStatus::InvalidArgument
        );
        take(json);
        assert_eq!(
            custos_session_remove_class_exclusion(session, class_exclusion, &raw mut json),
            CustosStatus::Ok
        );
        assert_eq!(take(json)["classExclusions"].as_array().expect("left").len(), 1);
        assert_eq!(
            custos_session_remove_class_exclusion(session, class_exclusion, &raw mut json),
            CustosStatus::NotFound
        );
        take(json);

        assert_eq!(
            custos_session_remove_exclusion(session, exclusion, &raw mut json),
            CustosStatus::Ok
        );
        take(json);
        assert_eq!(
            custos_session_snapshot(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        assert_eq!(take(json)["rootPath"], tree.path().to_str().expect("utf8"));
        assert_eq!(
            custos_session_cancel_scan(session, &raw mut json),
            CustosStatus::Ok
        );
        take(json);
        assert_eq!(
            custos_session_clear_activity(session, &raw mut json),
            CustosStatus::Ok
        );
        assert!(take(json)["activity"].as_array().expect("activity").is_empty());
        assert_eq!(
            custos_session_revoke_grant(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        assert!(take(json)["grants"].as_array().expect("grants").is_empty());
        assert_eq!(
            custos_session_snapshot(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        assert!(take(json).is_null());
        custos_session_free(session);
    }
}

#[test]
fn scan_without_callback_and_cancel_from_another_thread() {
    let state = tempfile::tempdir().expect("state");
    let tree = tempfile::tempdir().expect("tree");
    for index in 0..200 {
        fs::create_dir_all(tree.path().join(format!("d{index}/e"))).expect("mkdir");
    }
    struct Handle(*mut CustosSession);
    unsafe impl Send for Handle {}
    unsafe impl Sync for Handle {}
    let session = Handle(open(state.path()));
    unsafe {
        let mut json = ptr::null_mut();
        let path = c(tree.path().to_str().expect("utf8"));
        assert_eq!(
            custos_session_add_grant(session.0, path.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let grant = take(json)["grantId"].as_i64().expect("grant");
        std::thread::scope(|scope| {
            let session = &session;
            let canceller = scope.spawn(move || {
                let mut out = ptr::null_mut();
                for _ in 0..50 {
                    assert_eq!(
                        custos_session_cancel_scan(session.0, &raw mut out),
                        CustosStatus::Ok
                    );
                    take(out);
                }
            });
            assert_eq!(
                custos_session_scan(session.0, grant, None, ptr::null_mut(), &raw mut json),
                CustosStatus::Ok
            );
            take(json);
            canceller.join().expect("join");
        });
        custos_session_free(session.0);
    }
}

#[test]
fn cancel_after_begin_discards_the_run_and_stale_tickets_are_refused() {
    let state = tempfile::tempdir().expect("state");
    let tree = tempfile::tempdir().expect("tree");
    fs::write(tree.path().join("a"), "x").expect("write");
    unsafe {
        let session = open(state.path());
        let mut json = ptr::null_mut();
        let path = c(tree.path().to_str().expect("utf8"));
        assert_eq!(
            custos_session_add_grant(session, path.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let grant = take(json)["grantId"].as_i64().expect("grant");
        assert_eq!(
            custos_session_begin_scan(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        let started = take(json);
        assert_eq!(started["view"]["scanningGrantId"], grant);
        let generation = started["ticket"]["generation"].as_u64().expect("generation");
        assert_eq!(
            custos_session_cancel_scan(session, &raw mut json),
            CustosStatus::Ok
        );
        take(json);
        assert_eq!(
            custos_session_run_scan(session, grant, generation, None, ptr::null_mut(), &raw mut json),
            CustosStatus::Ok
        );
        let result = take(json);
        assert_eq!(result["outcome"]["accepted"], false);
        assert_eq!(result["outcome"]["snapshot"]["gaps"][0]["kind"], "cancelled");
        assert_eq!(
            custos_session_begin_scan(session, 9_999, &raw mut json),
            CustosStatus::NotFound
        );
        take(json);
        custos_session_free(session);
    }
}

fn touch_mtime(path: &std::path::Path, stamp: &str) {
    let status = std::process::Command::new("/usr/bin/touch")
        .args(["-t", stamp])
        .arg(path)
        .status()
        .expect("touch");
    assert!(status.success(), "touch -t {stamp}");
}

fn write_go_cache(root: &std::path::Path) {
    let cache = root.join("go-build");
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
}

#[test]
fn go_trim_entry_moves_and_restores_through_the_c_abi() {
    let state = tempfile::tempdir().expect("state");
    let tree = tempfile::tempdir().expect("tree");
    write_go_cache(tree.path());
    let session = open(state.path());
    let mut json = ptr::null_mut();
    unsafe {
        let path = c(tree.path().to_str().expect("utf8"));
        assert_eq!(
            custos_session_add_grant(session, path.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let grant = take(json)["grantId"].as_i64().expect("grant");
        assert_eq!(
            custos_session_scan(session, grant, None, ptr::null_mut(), &raw mut json),
            CustosStatus::Ok
        );
        take(json);
        assert_eq!(
            custos_session_plan(session, grant, &raw mut json),
            CustosStatus::Ok
        );
        let plan = take(json);
        assert!(plan["executableCount"].as_u64().expect("count") >= 1);
        let finding = plan["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .find(|finding| finding["kind"] == "goBuildCacheEntry")
            .expect("go finding");
        let finding_id = finding["id"].as_str().expect("id").to_owned();
        let relative = finding["relativePath"].as_str().expect("path").to_owned();
        let source = tree.path().join(&relative);
        assert!(source.is_file());

        let finding_c = c(&finding_id);
        assert_eq!(
            custos_session_move(session, grant, finding_c.as_ptr(), &raw mut json),
            CustosStatus::Ok
        );
        let moved = take(json);
        assert_eq!(moved["status"], "moved");
        let item = moved["custodyItemId"].as_i64().expect("item");
        assert!(!source.exists());

        assert_eq!(
            custos_session_list_custody(session, &raw mut json),
            CustosStatus::Ok
        );
        let listed = take(json);
        assert_eq!(listed.as_array().expect("list").len(), 1);
        assert_eq!(listed[0]["id"], item);
        assert_eq!(listed[0]["state"], "custodyConfirmed");

        assert_eq!(
            custos_session_restore(session, item, &raw mut json),
            CustosStatus::Ok
        );
        let restored = take(json);
        assert_eq!(restored["status"], "restored");
        assert!(source.is_file());
        custos_session_free(session);
    }
}

#[test]
fn panics_inside_a_request_become_a_status() {
    let mut json = ptr::null_mut();
    let status = unsafe {
        respond(&raw mut json, || -> Result<String, Failure> {
            panic!("injected")
        })
    };
    assert_eq!(status, CustosStatus::Panic);
    let body = take(json);
    assert_eq!(body["status"], "panic");
    assert!(!body["message"].as_str().unwrap_or("").contains("injected"));
}
