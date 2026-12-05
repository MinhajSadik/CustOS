use std::fs;
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

use custos_core::{Finding, FindingKind, LifecycleState, MUTATION_ENABLED, PlannedAction};
use custos_platform::{
    CustodyError, RestoreOutcome, fingerprint_at, move_to_custody, open_directory,
    reconcile_interrupted_move, restore_from_custody,
};
use custos_store::{CustodyJournal, CustodyState, JournalError};
use serde::Serialize;

use crate::session::SessionError;

pub(crate) const CUSTODY_JOURNAL_FOLDER: &str = "custody-journal";
pub(crate) const CUSTODY_HOLDINGS_FOLDER: &str = "custody";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MutationStatus {
    Moved,
    Restored,
    OccupiedIdentical,
    Skipped,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationOutcome {
    pub status: MutationStatus,
    pub custody_item_id: Option<i64>,
    pub finding_id: Option<String>,
    pub detail: String,
}

impl MutationOutcome {
    fn moved(id: i64, finding_id: &str) -> Self {
        Self {
            status: MutationStatus::Moved,
            custody_item_id: Some(id),
            finding_id: Some(finding_id.to_owned()),
            detail: "The entry was moved into recoverable custody.".to_owned(),
        }
    }

    fn restored(id: i64) -> Self {
        Self {
            status: MutationStatus::Restored,
            custody_item_id: Some(id),
            finding_id: None,
            detail: "The entry was restored to its original path.".to_owned(),
        }
    }

    fn occupied(id: i64) -> Self {
        Self {
            status: MutationStatus::OccupiedIdentical,
            custody_item_id: Some(id),
            finding_id: None,
            detail: "The destination name is occupied by identical content. Custody was kept."
                .to_owned(),
        }
    }

    fn skipped(id: Option<i64>, finding_id: Option<String>, detail: impl Into<String>) -> Self {
        Self {
            status: MutationStatus::Skipped,
            custody_item_id: id,
            finding_id,
            detail: detail.into(),
        }
    }

    fn refused(id: Option<i64>, finding_id: Option<String>, detail: impl Into<String>) -> Self {
        Self {
            status: MutationStatus::Refused,
            custody_item_id: id,
            finding_id,
            detail: detail.into(),
        }
    }
}

pub(crate) fn journal_directory(state_directory: &Path) -> PathBuf {
    state_directory.join(CUSTODY_JOURNAL_FOLDER)
}

pub(crate) fn holdings_directory(state_directory: &Path, grant_id: i64) -> PathBuf {
    state_directory
        .join(CUSTODY_HOLDINGS_FOLDER)
        .join(grant_id.to_string())
}

pub(crate) fn open_journal(state_directory: &Path) -> Result<CustodyJournal, SessionError> {
    CustodyJournal::open_or_create(&journal_directory(state_directory)).map_err(journal_error)
}

pub(crate) fn reconcile_open_items(
    state_directory: &Path,
    now_ms: i64,
) -> Result<usize, SessionError> {
    let mut journal = open_journal(state_directory)?;
    let records = journal.list_reconcilable().map_err(journal_error)?;
    let mut applied = 0;
    for record in records {
        let source = match open_directory(Path::new(&record.source_parent)) {
            Ok(descriptor) => descriptor,
            Err(_) => continue,
        };
        let custody = match open_directory(Path::new(&record.custody_parent)) {
            Ok(descriptor) => descriptor,
            Err(_) => continue,
        };
        let Ok((decision, fingerprint)) =
            reconcile_interrupted_move(&record, source.as_fd(), custody.as_fd())
        else {
            continue;
        };
        journal
            .apply_reconcile(record.id, decision, fingerprint, now_ms)
            .map_err(journal_error)?;
        applied += 1;
    }
    Ok(applied)
}

pub(crate) fn ensure_holdings(path: &Path) -> Result<(), SessionError> {
    fs::create_dir_all(path).map_err(|error| {
        SessionError::Mutation(format!("Could not create the custody folder: {error}"))
    })?;
    Ok(())
}

pub(crate) fn split_relative_path(relative_path: &str) -> Result<(&str, &str), SessionError> {
    let Some((parent, name)) = relative_path.rsplit_once('/') else {
        return Err(SessionError::Mutation(
            "The finding path is not inside a subdirectory of the granted folder.".to_owned(),
        ));
    };
    if name.is_empty() || name.contains('/') {
        return Err(SessionError::Mutation(
            "The finding path does not name a single file.".to_owned(),
        ));
    }
    Ok((parent, name))
}

pub(crate) fn require_executable_move(finding: &Finding) -> Result<(), SessionError> {
    if !MUTATION_ENABLED {
        return Err(SessionError::Mutation(
            "Mutation is disabled in this build.".to_owned(),
        ));
    }
    if !matches!(
        finding.kind,
        FindingKind::GoBuildCacheEntry | FindingKind::HomebrewCachePruneEntry
    ) {
        return Err(SessionError::Mutation(
            "Only Go build-cache trim entries and Homebrew download-cache age-prune entries can be moved in this build.".to_owned(),
        ));
    }
    if finding.state != LifecycleState::VerifiedDisposable {
        return Err(SessionError::Mutation(
            "That finding is not currently disposable.".to_owned(),
        ));
    }
    if !matches!(finding.action, PlannedAction::Move) || !finding.action.is_executable() {
        return Err(SessionError::Mutation(
            "That finding has no executable move action.".to_owned(),
        ));
    }
    Ok(())
}

pub(crate) fn move_qualified_entry(
    state_directory: &Path,
    grant_id: i64,
    grant_path: &str,
    finding: &Finding,
    go_running: bool,
    now_ms: i64,
) -> Result<MutationOutcome, SessionError> {
    require_executable_move(finding)?;
    if finding.kind == FindingKind::GoBuildCacheEntry && go_running {
        return Ok(MutationOutcome::refused(
            None,
            Some(finding.id.clone()),
            "A process named go was visible. Concurrent go commands may be using the cache, so the move was refused.",
        ));
    }
    let (relative_parent, source_name) = split_relative_path(&finding.relative_path)?;
    let source_parent = PathBuf::from(grant_path).join(relative_parent);
    let holdings = holdings_directory(state_directory, grant_id);
    ensure_holdings(&holdings)?;
    let source_parent_text = source_parent
        .to_str()
        .ok_or_else(|| SessionError::Mutation("The source path is not valid UTF-8.".to_owned()))?
        .to_owned();
    let custody_parent_text = holdings
        .to_str()
        .ok_or_else(|| SessionError::Mutation("The custody path is not valid UTF-8.".to_owned()))?
        .to_owned();

    let source_fd = match open_directory(&source_parent) {
        Ok(descriptor) => descriptor,
        Err(error) => {
            return Ok(MutationOutcome::refused(
                None,
                Some(finding.id.clone()),
                error.explanation(),
            ));
        }
    };
    let expected = match fingerprint_at(source_fd.as_fd(), source_name) {
        Ok(fingerprint) => fingerprint,
        Err(error) => {
            return Ok(MutationOutcome::skipped(
                None,
                Some(finding.id.clone()),
                error.explanation(),
            ));
        }
    };
    if expected.identity() != finding.identity {
        return Ok(MutationOutcome::skipped(
            None,
            Some(finding.id.clone()),
            "The file identity no longer matches the planned finding, so it was skipped.",
        ));
    }

    let mut journal = open_journal(state_directory)?;
    let custody_name = format!("{}-{}", finding.identity.inode, source_name);
    let id = journal
        .plan(
            &source_parent_text,
            source_name,
            &custody_parent_text,
            &custody_name,
            expected,
            now_ms,
        )
        .map_err(journal_error)?;
    journal.record_intent(id, now_ms).map_err(journal_error)?;

    let custody_fd = match open_directory(&holdings) {
        Ok(descriptor) => descriptor,
        Err(error) => {
            journal
                .mark_refused(id, &error.explanation(), now_ms)
                .map_err(journal_error)?;
            return Ok(MutationOutcome::refused(
                Some(id),
                Some(finding.id.clone()),
                error.explanation(),
            ));
        }
    };

    match move_to_custody(
        source_fd.as_fd(),
        source_name,
        custody_fd.as_fd(),
        &custody_name,
        &expected,
    ) {
        Ok(moved) => {
            journal
                .confirm_custody(id, moved, now_ms)
                .map_err(journal_error)?;
            Ok(MutationOutcome::moved(id, &finding.id))
        }
        Err(CustodyError::IdentityChanged) => {
            let detail = CustodyError::IdentityChanged.explanation();
            journal
                .mark_skipped(id, &detail, now_ms)
                .map_err(journal_error)?;
            Ok(MutationOutcome::skipped(
                Some(id),
                Some(finding.id.clone()),
                detail,
            ))
        }
        Err(error) => {
            let detail = error.explanation();
            journal
                .mark_refused(id, &detail, now_ms)
                .map_err(journal_error)?;
            Ok(MutationOutcome::refused(
                Some(id),
                Some(finding.id.clone()),
                detail,
            ))
        }
    }
}

pub(crate) fn restore_item(
    state_directory: &Path,
    item_id: i64,
    now_ms: i64,
) -> Result<MutationOutcome, SessionError> {
    if !MUTATION_ENABLED {
        return Err(SessionError::Mutation(
            "Mutation is disabled in this build.".to_owned(),
        ));
    }
    let mut journal = open_journal(state_directory)?;
    let record = journal
        .get(item_id)
        .map_err(journal_error)?
        .ok_or(SessionError::UnknownCustodyItem)?;
    if record.state != CustodyState::CustodyConfirmed && record.state != CustodyState::OccupiedIdentical
    {
        return Ok(MutationOutcome::refused(
            Some(item_id),
            None,
            format!("Custody item {item_id} is not in a restorable state."),
        ));
    }
    let custody_fd = match open_directory(Path::new(&record.custody_parent)) {
        Ok(descriptor) => descriptor,
        Err(error) => {
            return Ok(MutationOutcome::refused(
                Some(item_id),
                None,
                error.explanation(),
            ));
        }
    };
    let destination_fd = match open_directory(Path::new(&record.source_parent)) {
        Ok(descriptor) => descriptor,
        Err(error) => {
            return Ok(MutationOutcome::refused(
                Some(item_id),
                None,
                error.explanation(),
            ));
        }
    };
    match restore_from_custody(
        custody_fd.as_fd(),
        &record.custody_name,
        destination_fd.as_fd(),
        &record.source_name,
        &record.fingerprint,
    ) {
        Ok(RestoreOutcome::Restored(_)) => {
            journal.mark_restored(item_id, now_ms).map_err(journal_error)?;
            Ok(MutationOutcome::restored(item_id))
        }
        Ok(RestoreOutcome::OccupiedIdentical) => {
            journal
                .mark_occupied_identical(item_id, now_ms)
                .map_err(journal_error)?;
            Ok(MutationOutcome::occupied(item_id))
        }
        Err(error) => Ok(MutationOutcome::refused(
            Some(item_id),
            None,
            error.explanation(),
        )),
    }
}

fn journal_error(error: JournalError) -> SessionError {
    SessionError::Mutation(error.to_string())
}
