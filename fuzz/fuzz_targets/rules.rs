#![no_main]

use custos_core::{NameRule, PathScope, ScratchpadRule};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let mut parts = text.splitn(3, '\u{1}');
    let path = parts.next().unwrap_or("");
    let prefix = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("");
    let covered = PathScope::covers(path, prefix);
    if !path.is_empty() && path != "." {
        assert!(PathScope::covers(path, path));
    }
    if covered && !prefix.is_empty() && prefix != "." {
        assert!(path.starts_with(prefix));
    }
    if !prefix.is_empty() && prefix != "." && !name.is_empty() {
        assert!(PathScope::covers(&format!("{prefix}/{name}"), prefix));
        assert!(!PathScope::covers(&format!("{prefix}{name}"), prefix) || name.starts_with('/'));
    }
    let _ = NameRule::is_credential(name);
    let _ = NameRule::is_database(name);
    let _ = NameRule::protected_directory(name);
    let _ = NameRule::review_directory(name);
    let _ = ScratchpadRule::matches(path, prefix, name, true);
    assert!(!ScratchpadRule::matches(path, prefix, name, false));
});
