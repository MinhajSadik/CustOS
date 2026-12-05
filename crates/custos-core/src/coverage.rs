use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoverageGap {
    AccessDenied { path: String },
    RootUnavailable { code: i32 },
    NotDirectory,
    UnreadableName { parent_path: String },
    VolumeBoundary { path: String },
    DescentRefused { path: String },
    IdentityChanged { path: String },
    EntryBudget,
    DepthBudget,
    Cancelled,
    ListingFailed { path: String, code: i32 },
    WorkerFailed { path: String },
    ContainmentUnavailable,
}

fn display(path: &str) -> &str {
    if path.is_empty() {
        "the granted folder"
    } else {
        path
    }
}

impl CoverageGap {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::AccessDenied { .. } => "accessDenied",
            Self::RootUnavailable { .. } => "rootUnavailable",
            Self::NotDirectory => "notDirectory",
            Self::UnreadableName { .. } => "unreadableName",
            Self::VolumeBoundary { .. } => "volumeBoundary",
            Self::DescentRefused { .. } => "descentRefused",
            Self::IdentityChanged { .. } => "identityChanged",
            Self::EntryBudget => "entryBudget",
            Self::DepthBudget => "depthBudget",
            Self::Cancelled => "cancelled",
            Self::ListingFailed { .. } => "listingFailed",
            Self::WorkerFailed { .. } => "workerFailed",
            Self::ContainmentUnavailable => "containmentUnavailable",
        }
    }

    pub fn path(&self) -> Option<&str> {
        match self {
            Self::AccessDenied { path }
            | Self::VolumeBoundary { path }
            | Self::DescentRefused { path }
            | Self::IdentityChanged { path }
            | Self::ListingFailed { path, .. }
            | Self::WorkerFailed { path } => Some(path),
            Self::UnreadableName { parent_path } => Some(parent_path),
            Self::RootUnavailable { .. }
            | Self::NotDirectory
            | Self::EntryBudget
            | Self::DepthBudget
            | Self::Cancelled
            | Self::ContainmentUnavailable => None,
        }
    }

    pub fn system_code(&self) -> Option<i32> {
        match self {
            Self::RootUnavailable { code } | Self::ListingFailed { code, .. } => Some(*code),
            _ => None,
        }
    }

    pub fn explanation(&self) -> String {
        match self {
            Self::AccessDenied { path } => format!(
                "Access was denied while reading {}. Entries below it were not scanned.",
                display(path)
            ),
            Self::RootUnavailable { code } => {
                format!("The granted folder could not be opened (system code {code}).")
            }
            Self::NotDirectory => "The granted path is not a directory.".to_owned(),
            Self::UnreadableName { parent_path } => format!(
                "A name inside {} was not valid text. That entry was skipped.",
                display(parent_path)
            ),
            Self::VolumeBoundary { path } => {
                format!(
                    "{} is on another volume. Custos did not cross into it.",
                    display(path)
                )
            }
            Self::DescentRefused { path } => format!(
                "Custos refused to follow {}. It did not look like the directory that was listed.",
                display(path)
            ),
            Self::IdentityChanged { path } => format!(
                "{} changed identity before it could be listed. Its contents were not scanned.",
                display(path)
            ),
            Self::EntryBudget => {
                "The scan stopped because it reached the entry limit. The result is partial.".to_owned()
            }
            Self::DepthBudget => {
                "The scan did not descend past the depth limit. The result is partial.".to_owned()
            }
            Self::Cancelled => "The scan was cancelled. Entries not yet visited are absent.".to_owned(),
            Self::ListingFailed { path, code } => {
                format!("Listing {} failed (system code {code}).", display(path))
            }
            Self::WorkerFailed { path } => format!(
                "Custos stopped listing {} because of an internal error. The result is partial.",
                display(path)
            ),
            Self::ContainmentUnavailable => "This Mac did not confirm that listing stays inside the granted folder, so Custos did not scan it.".to_owned(),
        }
    }
}

impl Serialize for CoverageGap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("CoverageGap", 4)?;
        state.serialize_field("kind", self.kind())?;
        state.serialize_field("path", &self.path())?;
        state.serialize_field("code", &self.system_code())?;
        state.serialize_field("explanation", &self.explanation())?;
        state.end()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoverageNote {
    RootSymlinkFollowed { resolved_path: String },
}

impl CoverageNote {
    pub fn explanation(&self) -> String {
        match self {
            Self::RootSymlinkFollowed { resolved_path } => format!(
                "The granted path is a symbolic link. This scan listed {resolved_path} and did not follow links inside it."
            ),
        }
    }
}

impl Serialize for CoverageNote {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("CoverageNote", 3)?;
        match self {
            Self::RootSymlinkFollowed { resolved_path } => {
                state.serialize_field("kind", "rootSymlinkFollowed")?;
                state.serialize_field("resolvedPath", resolved_path)?;
            }
        }
        state.serialize_field("explanation", &self.explanation())?;
        state.end()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeReading {
    pub available_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub file_system: Option<String>,
    pub failure: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostFacts {
    pub operating_system_version: String,
    pub architecture: String,
    pub physical_memory_bytes: Option<u64>,
    pub model_identifier: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessObservation {
    pub claude_name_observed: bool,
    pub codex_name_observed: bool,
    pub copilot_name_observed: bool,
    pub go_name_observed: bool,
    pub failed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_serialize_with_machine_fields_and_explanation() {
        let gap = CoverageGap::ListingFailed {
            path: "a/b".to_owned(),
            code: 13,
        };
        let value = serde_json::to_value(&gap).expect("serialize");
        assert_eq!(value["kind"], "listingFailed");
        assert_eq!(value["path"], "a/b");
        assert_eq!(value["code"], 13);
        assert_eq!(value["explanation"], "Listing a/b failed (system code 13).");
        let root =
            serde_json::to_value(CoverageGap::AccessDenied { path: String::new() }).expect("serialize");
        assert_eq!(
            root["explanation"],
            "Access was denied while reading the granted folder. Entries below it were not scanned."
        );
    }
}
