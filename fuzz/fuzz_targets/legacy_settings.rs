#![no_main]

use std::collections::HashSet;

use custos_store::parse_legacy;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(legacy) = parse_legacy(data) {
        let grants: HashSet<i64> = legacy.state.grants.iter().map(|grant| grant.id).collect();
        assert_eq!(grants.len(), legacy.state.grants.len());
        assert!(legacy.state.exclusions.iter().all(|exclusion| grants.contains(&exclusion.grant_id)));
        assert!(legacy.state.activity.len() <= 100);
        let paths: HashSet<&str> = legacy.state.grants.iter().map(|grant| grant.path.as_str()).collect();
        assert_eq!(paths.len(), legacy.state.grants.len());
    }
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = custos_store::parse_internet_date(text);
    }
});
