#![forbid(unsafe_code)]

mod date;
mod legacy;
mod state;
mod store;

pub use date::parse_internet_date;
pub use legacy::{LegacyError, LegacyState, parse_legacy};
pub use state::{ActivityEvent, ClassExclusion, Exclusion, Grant, PersistedState};
pub use store::{
    APPLICATION_ID, DATABASE_NAME, LEGACY_STATE_NAME, OpenOutcome, STORE_SCHEMA_VERSION, Store, StoreError,
};
