use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

use custos_core::FileFingerprint;

pub const JOURNAL_SCHEMA_VERSION: i64 = 1;
pub const JOURNAL_APPLICATION_ID: i64 = 0x4375_734a;
pub const JOURNAL_DATABASE_NAME: &str = "custody-journal.sqlite3";

const SCHEMA: &str = "
CREATE TABLE custody_items (
    id INTEGER PRIMARY KEY,
    state TEXT NOT NULL,
    source_parent TEXT NOT NULL,
    source_name TEXT NOT NULL,
    custody_parent TEXT NOT NULL,
    custody_name TEXT NOT NULL,
    device INTEGER NOT NULL,
    inode INTEGER NOT NULL,
    size INTEGER NOT NULL,
    modified_at INTEGER NOT NULL,
    reason TEXT,
    updated_at_ms INTEGER NOT NULL
) STRICT;
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyState {
    Planned,
    IntentRecorded,
    CustodyConfirmed,
    Restored,
    OccupiedIdentical,
    Skipped,
    Refused,
    Unresolved,
}

impl CustodyState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::IntentRecorded => "intent_recorded",
            Self::CustodyConfirmed => "custody_confirmed",
            Self::Restored => "restored",
            Self::OccupiedIdentical => "occupied_identical",
            Self::Skipped => "skipped",
            Self::Refused => "refused",
            Self::Unresolved => "unresolved",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "planned" => Some(Self::Planned),
            "intent_recorded" => Some(Self::IntentRecorded),
            "custody_confirmed" => Some(Self::CustodyConfirmed),
            "restored" => Some(Self::Restored),
            "occupied_identical" => Some(Self::OccupiedIdentical),
            "skipped" => Some(Self::Skipped),
            "refused" => Some(Self::Refused),
            "unresolved" => Some(Self::Unresolved),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustodyRecord {
    pub id: i64,
    pub state: CustodyState,
    pub source_parent: String,
    pub source_name: String,
    pub custody_parent: String,
    pub custody_name: String,
    pub fingerprint: FileFingerprint,
    pub reason: Option<String>,
    pub updated_at_ms: i64,
}

#[derive(Debug, Error)]
pub enum JournalError {
    #[error("custody journal error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("{0}")]
    Message(String),
}

#[derive(Debug)]
pub struct CustodyJournal {
    connection: Connection,
    path: PathBuf,
}

impl CustodyJournal {
    pub fn create_disposable(directory: &Path) -> Result<Self, JournalError> {
        std::fs::create_dir_all(directory).map_err(|error| {
            JournalError::Message(format!("could not create journal folder: {error}"))
        })?;
        let path = directory.join(JOURNAL_DATABASE_NAME);
        let connection = Connection::open(&path)?;
        connection.pragma_update(None, "application_id", JOURNAL_APPLICATION_ID)?;
        connection.pragma_update(None, "user_version", JOURNAL_SCHEMA_VERSION)?;
        connection.pragma_update(None, "foreign_keys", true)?;
        connection.pragma_update(None, "secure_delete", true)?;
        connection.pragma_update(None, "synchronous", "FULL")?;
        connection.execute_batch(SCHEMA)?;
        Ok(Self { connection, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn plan(
        &mut self,
        source_parent: &str,
        source_name: &str,
        custody_parent: &str,
        custody_name: &str,
        fingerprint: FileFingerprint,
        now_ms: i64,
    ) -> Result<i64, JournalError> {
        self.connection.execute(
            "INSERT INTO custody_items (
                state, source_parent, source_name, custody_parent, custody_name,
                device, inode, size, modified_at, reason, updated_at_ms
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, ?10)",
            params![
                CustodyState::Planned.as_str(),
                source_parent,
                source_name,
                custody_parent,
                custody_name,
                fingerprint.device as i64,
                fingerprint.inode as i64,
                fingerprint.size as i64,
                fingerprint.modified_at,
                now_ms,
            ],
        )?;
        Ok(self.connection.last_insert_rowid())
    }

    pub fn record_intent(&mut self, id: i64, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::IntentRecorded, None, now_ms)
    }

    pub fn confirm_custody(
        &mut self,
        id: i64,
        fingerprint: FileFingerprint,
        now_ms: i64,
    ) -> Result<(), JournalError> {
        let changed = self.connection.execute(
            "UPDATE custody_items SET
                state = ?1,
                device = ?2,
                inode = ?3,
                size = ?4,
                modified_at = ?5,
                reason = NULL,
                updated_at_ms = ?6
             WHERE id = ?7",
            params![
                CustodyState::CustodyConfirmed.as_str(),
                fingerprint.device as i64,
                fingerprint.inode as i64,
                fingerprint.size as i64,
                fingerprint.modified_at,
                now_ms,
                id,
            ],
        )?;
        if changed != 1 {
            return Err(JournalError::Message(format!(
                "custody item {id} was not updated"
            )));
        }
        Ok(())
    }

    pub fn mark_restored(&mut self, id: i64, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Restored, None, now_ms)
    }

    pub fn mark_occupied_identical(&mut self, id: i64, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(
            id,
            CustodyState::OccupiedIdentical,
            Some("The destination name is occupied by identical content. Custody was kept."),
            now_ms,
        )
    }

    pub fn mark_skipped(&mut self, id: i64, reason: &str, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Skipped, Some(reason), now_ms)
    }

    pub fn mark_refused(&mut self, id: i64, reason: &str, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Refused, Some(reason), now_ms)
    }

    pub fn mark_unresolved(&mut self, id: i64, reason: &str, now_ms: i64) -> Result<(), JournalError> {
        self.set_state(id, CustodyState::Unresolved, Some(reason), now_ms)
    }

    pub fn apply_reconcile(
        &mut self,
        id: i64,
        decision: ReconcileDecision,
        fingerprint: Option<FileFingerprint>,
        now_ms: i64,
    ) -> Result<(), JournalError> {
        match decision {
            ReconcileDecision::Keep(state) => self.set_state(id, state, None, now_ms),
            ReconcileDecision::ConfirmCustody => {
                let fingerprint = fingerprint.ok_or_else(|| {
                    JournalError::Message("custody confirm requires a fingerprint".to_owned())
                })?;
                self.confirm_custody(id, fingerprint, now_ms)
            }
            ReconcileDecision::Unresolved(reason) => self.mark_unresolved(id, reason, now_ms),
            ReconcileDecision::Skip(reason) => self.mark_skipped(id, reason, now_ms),
        }
    }

    pub fn get(&self, id: i64) -> Result<Option<CustodyRecord>, JournalError> {
        self.connection
            .query_row(
                "SELECT id, state, source_parent, source_name, custody_parent, custody_name,
                        device, inode, size, modified_at, reason, updated_at_ms
                 FROM custody_items WHERE id = ?1",
                params![id],
                |row| {
                    let state_text: String = row.get(1)?;
                    let state = CustodyState::parse(&state_text).ok_or_else(|| {
                        rusqlite::Error::FromSqlConversionFailure(
                            1,
                            rusqlite::types::Type::Text,
                            Box::new(JournalError::Message(format!(
                                "unknown custody state {state_text}"
                            ))),
                        )
                    })?;
                    Ok(CustodyRecord {
                        id: row.get(0)?,
                        state,
                        source_parent: row.get(2)?,
                        source_name: row.get(3)?,
                        custody_parent: row.get(4)?,
                        custody_name: row.get(5)?,
                        fingerprint: FileFingerprint {
                            device: row.get::<_, i64>(6)? as u64,
                            inode: row.get::<_, i64>(7)? as u64,
                            size: row.get::<_, i64>(8)? as u64,
                            modified_at: row.get(9)?,
                        },
                        reason: row.get(10)?,
                        updated_at_ms: row.get(11)?,
                    })
                },
            )
            .optional()
            .map_err(JournalError::from)
    }

    fn set_state(
        &mut self,
        id: i64,
        state: CustodyState,
        reason: Option<&str>,
        now_ms: i64,
    ) -> Result<(), JournalError> {
        let changed = self.connection.execute(
            "UPDATE custody_items SET state = ?1, reason = ?2, updated_at_ms = ?3 WHERE id = ?4",
            params![state.as_str(), reason, now_ms, id],
        )?;
        if changed != 1 {
            return Err(JournalError::Message(format!(
                "custody item {id} was not updated"
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileDecision {
    Keep(CustodyState),
    ConfirmCustody,
    Unresolved(&'static str),
    Skip(&'static str),
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn disposable_journal_records_plan_and_transitions() {
        let folder = tempfile::tempdir().expect("temp");
        let mut journal = CustodyJournal::create_disposable(folder.path()).expect("journal");
        let fingerprint = FileFingerprint {
            device: 1,
            inode: 2,
            size: 3,
            modified_at: 4,
        };
        let id = journal
            .plan("/src", "a", "/custody", "a", fingerprint, 10)
            .expect("plan");
        let planned = journal.get(id).expect("get").expect("row");
        assert_eq!(planned.state, CustodyState::Planned);
        journal.record_intent(id, 11).expect("intent");
        journal
            .confirm_custody(id, fingerprint, 12)
            .expect("confirm");
        assert_eq!(
            journal.get(id).expect("get").expect("row").state,
            CustodyState::CustodyConfirmed
        );
        journal.mark_restored(id, 13).expect("restored");
        assert_eq!(
            journal.get(id).expect("get").expect("row").state,
            CustodyState::Restored
        );
    }
}
