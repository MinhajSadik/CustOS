#![no_main]

use custos_session::normalize_grant_path;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    if let Some(normalized) = normalize_grant_path(&text) {
        assert!(normalized.starts_with('/'));
        assert!(normalized == "/" || !normalized.ends_with('/'));
        assert!(!normalized.contains("//"));
        assert!(!normalized.split('/').any(|component| component == "." || component == ".."));
        assert_eq!(normalize_grant_path(&normalized).as_deref(), Some(normalized.as_str()));
    } else {
        assert!(!text.starts_with('/') || text.contains('\0'));
    }
});
