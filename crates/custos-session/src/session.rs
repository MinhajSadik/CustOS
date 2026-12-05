use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use custos_core::{
    CleanupPlan, FindingKind, HostFacts, MAXIMUM_CATALOG_ENTRIES, MAXIMUM_DIRECTORY_WORKERS,
    MUTATION_ENABLED, PLAN_STATEMENT, PRODUCT_VERSION, PlanExclusions, PreviewStatus, RULE_VERSION,
    Revalidation, ScanBudget, ScanSnapshot,
};
use custos_scan::{CancelToken, ScanPlatform, scan};
use custos_store::{
    ActivityEvent, ClassExclusion, Exclusion, Grant, OpenOutcome, PersistedState, STORE_SCHEMA_VERSION, Store,
};
use serde::Serialize;

use crate::mutation::{self, MutationOutcome};

const SAVE_FAILED: &str = "Custos could not save settings and left the previous settings unchanged. Changes from now on are kept only until you quit.";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SessionError {
    #[error("The path must be an absolute folder path.")]
    InvalidPath,
    #[error("That folder is not granted.")]
    UnknownGrant,
    #[error("That exclusion does not exist.")]
    UnknownExclusion,
    #[error("Custos does not recognise that finding class.")]
    UnknownClass,
    #[error("That custody item does not exist.")]
    UnknownCustodyItem,
    #[error("That finding is not in the current plan for the granted folder.")]
    UnknownFinding,
    #[error("Custos stopped using its settings after an internal error. Quit and reopen the app.")]
    Poisoned,
    #[error("{0}")]
    Mutation(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildInfo {
    pub product_version: &'static str,
    pub rule_version: &'static str,
    pub mutation_enabled: bool,
    pub store_schema_version: i64,
    pub maximum_catalog_entries: usize,
    pub maximum_directory_workers: usize,
    pub plan_statement: &'static str,
}

impl BuildInfo {
    pub fn current() -> Self {
        Self {
            product_version: PRODUCT_VERSION,
            rule_version: RULE_VERSION,
            mutation_enabled: MUTATION_ENABLED,
            store_schema_version: STORE_SCHEMA_VERSION,
            maximum_catalog_entries: MAXIMUM_CATALOG_ENTRIES,
            maximum_directory_workers: MAXIMUM_DIRECTORY_WORKERS,
            plan_statement: PLAN_STATEMENT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub grants: Vec<Grant>,
    pub exclusions: Vec<Exclusion>,
    pub class_exclusions: Vec<ClassExclusion>,
    pub activity: Vec<ActivityEvent>,
    pub can_persist: bool,
    pub blocking_error: Option<String>,
    pub notice: Option<String>,
    pub scanning_grant_id: Option<i64>,
    pub scanned_grant_ids: Vec<i64>,
    pub preview_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOutcome {
    pub accepted: bool,
    pub grant_id: i64,
    pub snapshot: ScanSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanTicket {
    pub grant_id: i64,
    pub generation: u64,
}

#[derive(Debug)]
struct ActiveScan {
    grant_id: i64,
    generation: u64,
    cancel: CancelToken,
}

#[derive(Debug)]
struct KeptSnapshot {
    id: u64,
    snapshot: ScanSnapshot,
}

#[derive(Debug)]
struct Inner {
    store: Option<Store>,
    state: PersistedState,
    blocking_error: Option<String>,
    notice: Option<String>,
    snapshots: HashMap<i64, KeptSnapshot>,
    generations: HashMap<i64, u64>,
    active: Option<ActiveScan>,
    next_snapshot_id: u64,
    preview_revision: u64,
}

impl Inner {
    fn persist(&mut self) {
        let Some(store) = self.store.as_mut() else {
            return;
        };
        if store.save(&self.state).is_err() {
            self.store = None;
            self.blocking_error = Some(SAVE_FAILED.to_owned());
        }
    }

    fn grant(&self, id: i64) -> Option<&Grant> {
        self.state.grants.iter().find(|grant| grant.id == id)
    }

    fn invalidate_previews(&mut self) {
        self.preview_revision = self.preview_revision.wrapping_add(1);
    }

    fn plan_exclusions(&self, grant_id: i64) -> PlanExclusions<'_> {
        PlanExclusions {
            paths: self
                .state
                .exclusions
                .iter()
                .filter(|exclusion| exclusion.grant_id == grant_id)
                .map(|exclusion| exclusion.relative_path.as_str())
                .collect(),
            kinds: self
                .state
                .class_exclusions
                .iter()
                .filter(|exclusion| exclusion.grant_id.is_none_or(|scope| scope == grant_id))
                .filter_map(|exclusion| FindingKind::from_identifier(&exclusion.kind))
                .collect(),
        }
    }

    fn bump(&mut self, grant_id: i64) -> u64 {
        let generation = self.generations.entry(grant_id).or_insert(0);
        *generation += 1;
        *generation
    }
}

#[derive(Debug)]
pub struct Session<P: ScanPlatform> {
    platform: P,
    budget: ScanBudget,
    state_directory: Option<PathBuf>,
    inner: Mutex<Inner>,
}

impl<P: ScanPlatform> Session<P> {
    pub fn open(platform: P, state_directory: &Path) -> Self {
        let now = platform.now_ms();
        let (store, state, blocking_error, notice) = match Store::open(state_directory, now) {
            OpenOutcome::Ready { store, state, notice } => (Some(*store), state, None, notice),
            OpenOutcome::Unavailable { reason } => (
                None,
                PersistedState::default(),
                Some(format!(
                    "{reason} Scanning still works until you quit, and nothing will be saved."
                )),
                None,
            ),
        };
        let should_reconcile = store.is_some();
        let session = Self::with_parts(
            platform,
            Some(state_directory.to_path_buf()),
            store,
            state,
            blocking_error,
            notice,
        );
        if should_reconcile {
            let _ = mutation::reconcile_open_items(state_directory, now);
        }
        session
    }

    pub fn in_memory(platform: P, reason: &str) -> Self {
        Self::with_parts(
            platform,
            None,
            None,
            PersistedState::default(),
            Some(reason.to_owned()),
            None,
        )
    }

    fn with_parts(
        platform: P,
        state_directory: Option<PathBuf>,
        store: Option<Store>,
        state: PersistedState,
        blocking_error: Option<String>,
        notice: Option<String>,
    ) -> Self {
        Self {
            platform,
            budget: ScanBudget::read_only_default(),
            state_directory,
            inner: Mutex::new(Inner {
                store,
                state,
                blocking_error,
                notice,
                snapshots: HashMap::new(),
                generations: HashMap::new(),
                active: None,
                next_snapshot_id: 1,
                preview_revision: 1,
            }),
        }
    }

    pub fn with_budget(mut self, budget: ScanBudget) -> Self {
        self.budget = budget;
        self
    }

    fn lock(&self) -> Result<MutexGuard<'_, Inner>, SessionError> {
        self.inner.lock().map_err(|_| SessionError::Poisoned)
    }

    fn view_of(inner: &Inner) -> SessionView {
        let mut scanned: Vec<i64> = inner.snapshots.keys().copied().collect();
        scanned.sort_unstable();
        SessionView {
            grants: inner.state.grants.clone(),
            exclusions: inner.state.exclusions.clone(),
            class_exclusions: inner.state.class_exclusions.clone(),
            activity: inner.state.activity.iter().rev().cloned().collect(),
            can_persist: inner.store.is_some(),
            blocking_error: inner.blocking_error.clone(),
            notice: inner.notice.clone(),
            scanning_grant_id: inner.active.as_ref().map(|active| active.grant_id),
            scanned_grant_ids: scanned,
            preview_revision: inner.preview_revision,
        }
    }

    pub fn view(&self) -> Result<SessionView, SessionError> {
        Ok(Self::view_of(&*self.lock()?))
    }

    pub fn host(&self) -> HostFacts {
        self.platform.host()
    }

    pub fn add_grant(&self, path: &str) -> Result<(i64, SessionView), SessionError> {
        let cleaned = crate::path::normalize_grant_path(path).ok_or(SessionError::InvalidPath)?;
        let now = self.platform.now_ms();
        let mut inner = self.lock()?;
        if let Some(existing) = inner.state.grants.iter().find(|grant| grant.path == cleaned) {
            let id = existing.id;
            return Ok((id, Self::view_of(&inner)));
        }
        let id = inner.state.allocate_id();
        inner.state.grants.push(Grant {
            id,
            path: cleaned.clone(),
            created_at_ms: now,
        });
        inner.state.record_activity(
            now,
            "grantAdded",
            &cleaned,
            "Granted a folder for metadata scanning.",
        );
        inner.invalidate_previews();
        inner.persist();
        Ok((id, Self::view_of(&inner)))
    }

    pub fn revoke_grant(&self, id: i64) -> Result<SessionView, SessionError> {
        let now = self.platform.now_ms();
        let mut inner = self.lock()?;
        let path = inner
            .grant(id)
            .map(|grant| grant.path.clone())
            .ok_or(SessionError::UnknownGrant)?;
        inner.bump(id);
        if inner.active.as_ref().is_some_and(|active| active.grant_id == id)
            && let Some(active) = inner.active.take()
        {
            active.cancel.request();
        }
        inner.snapshots.remove(&id);
        inner.state.grants.retain(|grant| grant.id != id);
        inner
            .state
            .exclusions
            .retain(|exclusion| exclusion.grant_id != id);
        inner
            .state
            .class_exclusions
            .retain(|exclusion| exclusion.grant_id != Some(id));
        inner.invalidate_previews();
        inner.state.record_activity(
            now,
            "grantRevoked",
            &path,
            "Revoked a folder. Its scan results were dropped.",
        );
        inner.persist();
        Ok(Self::view_of(&inner))
    }

    pub fn add_exclusion(&self, grant_id: i64, relative_path: &str) -> Result<SessionView, SessionError> {
        let mut inner = self.lock()?;
        if inner.grant(grant_id).is_none() {
            return Err(SessionError::UnknownGrant);
        }
        let stored = if relative_path.is_empty() {
            "."
        } else {
            relative_path
        };
        let exists = inner
            .state
            .exclusions
            .iter()
            .any(|exclusion| exclusion.grant_id == grant_id && exclusion.relative_path == stored);
        if !exists {
            let id = inner.state.allocate_id();
            inner.state.exclusions.push(Exclusion {
                id,
                grant_id,
                relative_path: stored.to_owned(),
            });
            inner.invalidate_previews();
            inner.persist();
        }
        Ok(Self::view_of(&inner))
    }

    pub fn remove_exclusion(&self, id: i64) -> Result<SessionView, SessionError> {
        let mut inner = self.lock()?;
        let before = inner.state.exclusions.len();
        inner.state.exclusions.retain(|exclusion| exclusion.id != id);
        if inner.state.exclusions.len() == before {
            return Err(SessionError::UnknownExclusion);
        }
        inner.invalidate_previews();
        inner.persist();
        Ok(Self::view_of(&inner))
    }

    pub fn add_class_exclusion(
        &self,
        grant_id: Option<i64>,
        kind: &str,
    ) -> Result<SessionView, SessionError> {
        let kind = FindingKind::from_identifier(kind).ok_or(SessionError::UnknownClass)?;
        let mut inner = self.lock()?;
        if let Some(grant_id) = grant_id
            && inner.grant(grant_id).is_none()
        {
            return Err(SessionError::UnknownGrant);
        }
        let exists = inner
            .state
            .class_exclusions
            .iter()
            .any(|exclusion| exclusion.grant_id == grant_id && exclusion.kind == kind.as_str());
        if !exists {
            let id = inner.state.allocate_id();
            inner.state.class_exclusions.push(ClassExclusion {
                id,
                grant_id,
                kind: kind.as_str().to_owned(),
            });
            inner.invalidate_previews();
            inner.persist();
        }
        Ok(Self::view_of(&inner))
    }

    pub fn remove_class_exclusion(&self, id: i64) -> Result<SessionView, SessionError> {
        let mut inner = self.lock()?;
        let before = inner.state.class_exclusions.len();
        inner
            .state
            .class_exclusions
            .retain(|exclusion| exclusion.id != id);
        if inner.state.class_exclusions.len() == before {
            return Err(SessionError::UnknownExclusion);
        }
        inner.invalidate_previews();
        inner.persist();
        Ok(Self::view_of(&inner))
    }

    pub fn clear_activity(&self) -> Result<SessionView, SessionError> {
        let mut inner = self.lock()?;
        inner.state.activity.clear();
        inner.persist();
        Ok(Self::view_of(&inner))
    }

    pub fn snapshot(&self, grant_id: i64) -> Result<Option<ScanSnapshot>, SessionError> {
        Ok(self
            .lock()?
            .snapshots
            .get(&grant_id)
            .map(|kept| kept.snapshot.clone()))
    }

    pub fn plan(&self, grant_id: i64) -> Result<CleanupPlan, SessionError> {
        let path = self
            .lock()?
            .grant(grant_id)
            .map(|grant| grant.path.clone())
            .ok_or(SessionError::UnknownGrant)?;
        let current = Revalidation {
            root_state: self.platform.root_state(&path),
            processes: self.platform.processes(),
        };
        let checked_at_ms = self.platform.now_ms();
        let inner = self.lock()?;
        if inner.grant(grant_id).is_none() {
            return Err(SessionError::UnknownGrant);
        }
        let kept = inner.snapshots.get(&grant_id);
        let preview = PreviewStatus::evaluate(
            kept.map(|kept| (&kept.snapshot, kept.id)),
            inner.preview_revision,
            current,
            checked_at_ms,
        );
        let findings = kept.map(|kept| kept.snapshot.findings.as_slice()).unwrap_or(&[]);
        Ok(CleanupPlan::make(
            findings,
            &inner.plan_exclusions(grant_id),
            preview,
        ))
    }

    pub fn begin_scan(&self, grant_id: i64) -> Result<ScanTicket, SessionError> {
        let mut inner = self.lock()?;
        if inner.grant(grant_id).is_none() {
            return Err(SessionError::UnknownGrant);
        }
        if let Some(previous) = inner.active.take() {
            previous.cancel.request();
            inner.bump(previous.grant_id);
        }
        let generation = inner.bump(grant_id);
        inner.active = Some(ActiveScan {
            grant_id,
            generation,
            cancel: CancelToken::new(),
        });
        Ok(ScanTicket { grant_id, generation })
    }

    pub fn run_scan(
        &self,
        ticket: ScanTicket,
        progress: &mut dyn FnMut(u64),
    ) -> Result<ScanOutcome, SessionError> {
        let ScanTicket { grant_id, generation } = ticket;
        let (path, cancel) = {
            let inner = self.lock()?;
            let path = inner
                .grant(grant_id)
                .map(|grant| grant.path.clone())
                .ok_or(SessionError::UnknownGrant)?;
            let cancel = match inner.active.as_ref() {
                Some(active) if active.grant_id == grant_id && active.generation == generation => {
                    active.cancel.clone()
                }
                _ => {
                    let stale = CancelToken::new();
                    stale.request();
                    stale
                }
            };
            (path, cancel)
        };
        let snapshot = scan(&self.platform, &path, self.budget, &cancel, progress);
        let now = self.platform.now_ms();
        let mut inner = self.lock()?;
        if inner
            .active
            .as_ref()
            .is_some_and(|active| active.grant_id == grant_id && active.generation == generation)
        {
            inner.active = None;
        }
        let accepted =
            inner.generations.get(&grant_id) == Some(&generation) && inner.grant(grant_id).is_some();
        if accepted {
            let (kind, summary) = if snapshot.was_cancelled() {
                (
                    "scanCancelled",
                    format!(
                        "Scan cancelled. Visited {} entries. Result is partial.",
                        snapshot.visited_entries
                    ),
                )
            } else if snapshot.is_complete() {
                (
                    "scanFinished",
                    format!(
                        "Scan finished. Visited {} entries. Protected or review findings: {}.",
                        snapshot.visited_entries,
                        snapshot.findings.len()
                    ),
                )
            } else {
                (
                    "scanFinished",
                    format!(
                        "Scan finished with partial coverage. Visited {} entries. Findings: {}.",
                        snapshot.visited_entries,
                        snapshot.findings.len()
                    ),
                )
            };
            inner
                .state
                .record_activity(now, kind, &snapshot.root_path, &summary);
            let id = inner.next_snapshot_id;
            inner.next_snapshot_id = id.wrapping_add(1);
            inner.snapshots.insert(
                grant_id,
                KeptSnapshot {
                    id,
                    snapshot: snapshot.clone(),
                },
            );
            inner.invalidate_previews();
            inner.persist();
        }
        Ok(ScanOutcome {
            accepted,
            grant_id,
            snapshot,
        })
    }

    pub fn scan(&self, grant_id: i64, progress: &mut dyn FnMut(u64)) -> Result<ScanOutcome, SessionError> {
        let ticket = self.begin_scan(grant_id)?;
        self.run_scan(ticket, progress)
    }

    pub fn cancel_scan(&self) -> Result<SessionView, SessionError> {
        let now = self.platform.now_ms();
        let mut inner = self.lock()?;
        if let Some(active) = inner.active.take() {
            inner.bump(active.grant_id);
            active.cancel.request();
            let path = inner
                .grant(active.grant_id)
                .map(|grant| grant.path.clone())
                .unwrap_or_default();
            inner.state.record_activity(
                now,
                "scanCancelled",
                &path,
                "Scan cancelled before a new result was kept.",
            );
            inner.persist();
        }
        Ok(Self::view_of(&inner))
    }

    pub fn move_finding(
        &self,
        grant_id: i64,
        finding_id: &str,
    ) -> Result<MutationOutcome, SessionError> {
        let state_directory = self
            .state_directory
            .as_ref()
            .ok_or_else(|| {
                SessionError::Mutation(
                    "Custody requires a settings folder. Open a session with a state directory."
                        .to_owned(),
                )
            })?
            .clone();
        let plan = self.plan(grant_id)?;
        let finding = plan
            .findings
            .iter()
            .find(|finding| finding.id == finding_id)
            .cloned()
            .ok_or(SessionError::UnknownFinding)?;
        let grant_path = self
            .lock()?
            .grant(grant_id)
            .map(|grant| grant.path.clone())
            .ok_or(SessionError::UnknownGrant)?;
        let go_running = self.platform.processes().go_name_observed;
        let now = self.platform.now_ms();
        let outcome = mutation::move_qualified_entry(
            &state_directory,
            grant_id,
            &grant_path,
            &finding,
            go_running,
            now,
        )?;
        let mut inner = self.lock()?;
        let summary = match outcome.status {
            mutation::MutationStatus::Moved => format!(
                "Moved {} into recoverable custody (item {}).",
                finding.relative_path,
                outcome.custody_item_id.unwrap_or(0)
            ),
            mutation::MutationStatus::Skipped => {
                format!("Skipped move for {}: {}", finding.relative_path, outcome.detail)
            }
            mutation::MutationStatus::Refused => {
                format!("Refused move for {}: {}", finding.relative_path, outcome.detail)
            }
            mutation::MutationStatus::Restored | mutation::MutationStatus::OccupiedIdentical => {
                outcome.detail.clone()
            }
        };
        inner.state.record_activity(
            now,
            "custodyMove",
            &finding.relative_path,
            &summary,
        );
        inner.invalidate_previews();
        inner.persist();
        Ok(outcome)
    }

    pub fn restore_custody(&self, item_id: i64) -> Result<MutationOutcome, SessionError> {
        let state_directory = self
            .state_directory
            .as_ref()
            .ok_or_else(|| {
                SessionError::Mutation(
                    "Custody requires a settings folder. Open a session with a state directory."
                        .to_owned(),
                )
            })?
            .clone();
        let now = self.platform.now_ms();
        let outcome = mutation::restore_item(&state_directory, item_id, now)?;
        let mut inner = self.lock()?;
        inner.state.record_activity(
            now,
            "custodyRestore",
            &item_id.to_string(),
            &outcome.detail,
        );
        inner.invalidate_previews();
        inner.persist();
        Ok(outcome)
    }

    pub fn list_custody(&self) -> Result<Vec<custos_store::CustodyRecord>, SessionError> {
        let state_directory = self
            .state_directory
            .as_ref()
            .ok_or_else(|| {
                SessionError::Mutation(
                    "Custody requires a settings folder. Open a session with a state directory."
                        .to_owned(),
                )
            })?
            .clone();
        let journal = mutation::open_journal(&state_directory)?;
        journal.list_all().map_err(|error| SessionError::Mutation(error.to_string()))
    }
}
