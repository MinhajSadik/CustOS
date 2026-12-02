use std::collections::{HashMap, HashSet};

use custos_core::ACTIVITY_CAPACITY;
use serde::Deserialize;

use crate::date::parse_internet_date;
use crate::state::{Exclusion, Grant, PersistedState};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LegacyError {
    #[error("it uses settings schema {0}, which this version does not import")]
    UnsupportedSchema(i64),
    #[error("it is not valid version 1 settings")]
    Malformed,
    #[error("it contains a date that is not in the expected format")]
    BadDate,
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "schemaVersion")]
    schema_version: i64,
}

#[derive(Deserialize)]
struct FileV1 {
    #[serde(rename = "schemaVersion")]
    _schema_version: i64,
    grants: Vec<GrantV1>,
    exclusions: Vec<ExclusionV1>,
    activity: Vec<ActivityV1>,
}

#[derive(Deserialize)]
struct GrantV1 {
    id: String,
    path: String,
    #[serde(rename = "createdAt")]
    created_at: String,
}

#[derive(Deserialize)]
struct ExclusionV1 {
    #[serde(rename = "grantID")]
    grant_id: String,
    #[serde(rename = "relativePath")]
    relative_path: String,
}

#[derive(Deserialize)]
struct ActivityV1 {
    at: String,
    kind: String,
    #[serde(rename = "rootPath")]
    root_path: String,
    summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyState {
    pub state: PersistedState,
    pub dropped_exclusions: usize,
    pub dropped_activity: usize,
}

pub fn parse_legacy(bytes: &[u8]) -> Result<LegacyState, LegacyError> {
    let header: Header = serde_json::from_slice(bytes).map_err(|_| LegacyError::Malformed)?;
    if header.schema_version != 1 {
        return Err(LegacyError::UnsupportedSchema(header.schema_version));
    }
    let file: FileV1 = serde_json::from_slice(bytes).map_err(|_| LegacyError::Malformed)?;
    let mut state = PersistedState::default();
    let mut ids: HashMap<String, i64> = HashMap::new();
    let mut paths: HashMap<String, i64> = HashMap::new();
    for grant in file.grants {
        if grant.path.is_empty() {
            return Err(LegacyError::Malformed);
        }
        let created_at_ms = parse_internet_date(&grant.created_at).ok_or(LegacyError::BadDate)?;
        let id = match paths.get(&grant.path) {
            Some(existing) => *existing,
            None => {
                let id = state.allocate_id();
                paths.insert(grant.path.clone(), id);
                state.grants.push(Grant {
                    id,
                    path: grant.path,
                    created_at_ms,
                });
                id
            }
        };
        ids.insert(grant.id, id);
    }
    let mut dropped_exclusions = 0;
    let mut seen: HashSet<(i64, String)> = HashSet::new();
    for exclusion in file.exclusions {
        let Some(grant_id) = ids.get(&exclusion.grant_id).copied() else {
            dropped_exclusions += 1;
            continue;
        };
        if !seen.insert((grant_id, exclusion.relative_path.clone())) {
            dropped_exclusions += 1;
            continue;
        }
        let id = state.allocate_id();
        state.exclusions.push(Exclusion {
            id,
            grant_id,
            relative_path: exclusion.relative_path,
        });
    }
    let total_activity = file.activity.len();
    let keep_from = total_activity.saturating_sub(ACTIVITY_CAPACITY);
    for event in file.activity.into_iter().skip(keep_from) {
        let at_ms = parse_internet_date(&event.at).ok_or(LegacyError::BadDate)?;
        state.record_activity(at_ms, &event.kind, &event.root_path, &event.summary);
    }
    Ok(LegacyState {
        state,
        dropped_exclusions,
        dropped_activity: keep_from,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWIFT_V1: &str = r#"{
  "activity" : [
    {
      "at" : "2026-12-01T00:52:00Z",
      "id" : "8E3C0C1E-7C19-4B6B-9C59-2E36F1E1A001",
      "kind" : "grantAdded",
      "rootPath" : "/Users/example/Projects",
      "summary" : "Granted a folder for metadata scanning."
    }
  ],
  "exclusions" : [
    {
      "grantID" : "11111111-2222-3333-4444-555555555555",
      "id" : "8E3C0C1E-7C19-4B6B-9C59-2E36F1E1A002",
      "relativePath" : "node_modules"
    },
    {
      "grantID" : "99999999-2222-3333-4444-555555555555",
      "id" : "8E3C0C1E-7C19-4B6B-9C59-2E36F1E1A003",
      "relativePath" : "orphan"
    }
  ],
  "grants" : [
    {
      "createdAt" : "2026-12-01T00:52:00Z",
      "id" : "11111111-2222-3333-4444-555555555555",
      "path" : "/Users/example/Projects"
    }
  ],
  "schemaVersion" : 1
}"#;

    #[test]
    fn imports_swift_written_settings() {
        let legacy = parse_legacy(SWIFT_V1.as_bytes()).expect("parse");
        assert_eq!(legacy.state.grants.len(), 1);
        assert_eq!(legacy.state.grants[0].path, "/Users/example/Projects");
        assert_eq!(legacy.state.grants[0].created_at_ms, 1_796_086_320_000);
        assert_eq!(legacy.state.exclusions.len(), 1);
        assert_eq!(legacy.state.exclusions[0].grant_id, legacy.state.grants[0].id);
        assert_eq!(legacy.dropped_exclusions, 1);
        assert_eq!(legacy.state.activity.len(), 1);
        assert_eq!(legacy.state.activity[0].kind, "grantAdded");
    }

    #[test]
    fn refuses_other_schemas_and_malformed_files() {
        assert_eq!(
            parse_legacy(br#"{"schemaVersion":2,"other":true}"#),
            Err(LegacyError::UnsupportedSchema(2))
        );
        assert_eq!(parse_legacy(b"keep"), Err(LegacyError::Malformed));
        assert_eq!(
            parse_legacy(br#"{"schemaVersion":1}"#),
            Err(LegacyError::Malformed)
        );
        let bad_date = SWIFT_V1.replace(
            "\"createdAt\" : \"2026-12-01T00:52:00Z\"",
            "\"createdAt\" : \"yesterday\"",
        );
        assert_eq!(parse_legacy(bad_date.as_bytes()), Err(LegacyError::BadDate));
    }
}
