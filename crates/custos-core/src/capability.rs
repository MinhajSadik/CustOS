use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityStatus {
    Available,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    pub name: String,
    pub status: CapabilityStatus,
    pub detail: String,
}

impl Capability {
    pub fn available(name: &str, detail: &str) -> Self {
        Self {
            name: name.to_owned(),
            status: CapabilityStatus::Available,
            detail: detail.to_owned(),
        }
    }

    pub fn unavailable(name: &str, detail: &str) -> Self {
        Self {
            name: name.to_owned(),
            status: CapabilityStatus::Unavailable,
            detail: detail.to_owned(),
        }
    }

    pub fn cleanup_actions() -> Self {
        if crate::contract::MUTATION_ENABLED {
            Self::available(
                "Cleanup actions",
                "Go build-cache trim entries and Homebrew download-cache age-prune entries can be moved into recoverable same-volume custody and restored. Purge stays disabled.",
            )
        } else {
            Self::unavailable(
                "Cleanup actions",
                "Moving, quarantining, and deleting are disabled until their safety checks pass.",
            )
        }
    }
}
