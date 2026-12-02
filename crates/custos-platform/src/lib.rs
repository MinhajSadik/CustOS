#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::{
    MacPlatform, MacRoot, containment_capability, host_facts, platform_capabilities, process_observation,
    volume_reading,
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
