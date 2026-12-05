#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::{
    CustodyError, MacPlatform, MacRoot, PathPresence, RestoreOutcome, containment_capability,
    directory_device, fingerprint_at, host_facts, move_to_custody, observe_path, open_directory,
    open_fixture_directory, platform_capabilities, process_observation, reconcile_interrupted_move,
    restore_from_custody, volume_reading, volume_supports_rename_excl, write_fixture_file,
};

#[cfg(target_os = "macos")]
pub type NativePlatform = MacPlatform;

#[cfg(target_os = "macos")]
pub fn native() -> NativePlatform {
    MacPlatform::new()
}

#[cfg(not(target_os = "macos"))]
compile_error!(
    "custos-platform has no adapter for this target yet. Only macOS is implemented; Windows and Linux adapters are planned (REQ-OS-0100, REQ-OS-0200)."
);
