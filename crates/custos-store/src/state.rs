use custos_core::ACTIVITY_CAPACITY;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grant {
    pub id: i64,
    pub path: String,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exclusion {
    pub id: i64,
    pub grant_id: i64,
    pub relative_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassExclusion {
    pub id: i64,
    pub grant_id: Option<i64>,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub id: i64,
    pub at_ms: i64,
    pub kind: String,
    pub root_path: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedState {
    pub grants: Vec<Grant>,
    pub exclusions: Vec<Exclusion>,
    pub class_exclusions: Vec<ClassExclusion>,
    pub activity: Vec<ActivityEvent>,
    pub(crate) next_id: i64,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            grants: Vec::new(),
            exclusions: Vec::new(),
            class_exclusions: Vec::new(),
            activity: Vec::new(),
            next_id: 1,
        }
    }
}

impl PersistedState {
    pub fn allocate_id(&mut self) -> i64 {
        let id = self.next_id.max(1);
        self.next_id = id.saturating_add(1);
        id
    }

    pub fn next_id(&self) -> i64 {
        self.next_id
    }

    pub fn record_activity(&mut self, at_ms: i64, kind: &str, root_path: &str, summary: &str) {
        let id = self.allocate_id();
        self.activity.push(ActivityEvent {
            id,
            at_ms,
            kind: kind.to_owned(),
            root_path: root_path.to_owned(),
            summary: summary.to_owned(),
        });
        if self.activity.len() > ACTIVITY_CAPACITY {
            let excess = self.activity.len() - ACTIVITY_CAPACITY;
            self.activity.drain(..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_log_drops_oldest_past_capacity() {
        let mut state = PersistedState::default();
        for index in 0..105 {
            state.record_activity(index, "scanFinished", "/tmp", &format!("count {index}"));
        }
        assert_eq!(state.activity.len(), 100);
        assert_eq!(
            state.activity.first().map(|event| event.summary.as_str()),
            Some("count 5")
        );
        assert_eq!(
            state.activity.last().map(|event| event.summary.as_str()),
            Some("count 104")
        );
        assert!(
            !state
                .activity
                .iter()
                .any(|event| event.summary.contains("CANARY"))
        );
        let ids: Vec<i64> = state.activity.iter().map(|event| event.id).collect();
        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
