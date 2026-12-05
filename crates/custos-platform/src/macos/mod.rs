#[allow(unsafe_code)]
mod attributes;
#[allow(unsafe_code)]
mod custody;
mod lister;
mod probes;
#[allow(unsafe_code)]
mod sysctl;

use std::time::{SystemTime, UNIX_EPOCH};

use custos_core::{Capability, CoverageGap, DirectoryJob, HostFacts, ProcessObservation, VolumeReading};
use custos_scan::{CancelToken, DirectoryPage, PreparedRoot, ScanPlatform};

pub use custody::{
    CustodyError, PathPresence, RestoreOutcome, directory_device, fingerprint_at, move_to_custody,
    observe_path, open_directory, open_fixture_directory, reconcile_interrupted_move,
    restore_from_custody, volume_supports_rename_excl, write_fixture_file,
};
pub use lister::{MacRoot, containment_capability};
pub use probes::{host_facts, process_observation, volume_reading};

#[derive(Debug, Clone, Copy, Default)]
pub struct MacPlatform;

impl MacPlatform {
    pub fn new() -> Self {
        Self
    }
}

impl ScanPlatform for MacPlatform {
    type Root = MacRoot;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<MacRoot>, CoverageGap> {
        lister::prepare_root(path)
    }

    fn list(&self, root: &MacRoot, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage {
        lister::list(root, job, cancel)
    }

    fn volume(&self, path: &str) -> VolumeReading {
        volume_reading(path)
    }

    fn processes(&self) -> ProcessObservation {
        process_observation()
    }

    fn host(&self) -> HostFacts {
        host_facts()
    }

    fn capabilities(&self) -> Vec<Capability> {
        platform_capabilities()
    }

    fn now_ms(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }
}

pub fn platform_capabilities() -> Vec<Capability> {
    let processes = process_observation();
    let volume = volume_reading("/");
    vec![
        Capability::available(
            "Folder listing",
            "Lists names, sizes, and identifiers in granted folders without reading contents. Folders that macOS protects are reported as access denied.",
        ),
        containment_capability(),
        if processes.failed {
            Capability::unavailable(
                "Process names",
                "Process names could not be read, so agent activity is reported as unknown.",
            )
        } else {
            Capability::available(
                "Process names",
                "Executable names are read to mark agent files as active. Command lines are not read.",
            )
        },
        match volume.failure {
            None => Capability::available(
                "Volume capacity",
                "Available and total capacity are read with statfs.",
            ),
            Some(failure) => Capability::unavailable("Volume capacity", &failure),
        },
        Capability::cleanup_actions(),
    ]
}
