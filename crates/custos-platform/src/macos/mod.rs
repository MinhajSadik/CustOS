mod lister;
mod probes;
#[allow(unsafe_code)]
mod sysctl;

use std::time::{SystemTime, UNIX_EPOCH};

use custos_core::{CoverageGap, DirectoryJob, HostFacts, ProcessObservation, VolumeReading};
use custos_scan::{CancelToken, DirectoryPage, PreparedRoot, ScanPlatform};

pub use lister::MacRoot;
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

    fn now_ms(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }
}
