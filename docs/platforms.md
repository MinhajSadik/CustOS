# Platform ports (Wave G)

Custos ships a **macOS** shell and a **macOS-only** `custos-platform` adapter today. Windows and Linux are requirements (REQ-OS-0100, REQ-OS-0200), not implementations.

## Order

1. **Windows** first (DEC-PROD-003, REQ-OS-0100, phase 9)
2. **One named Linux desktop** after Windows lessons (REQ-OS-0200)

Each OS needs P8 (honest platform fallbacks) before a release claim for that OS. Portable crates (`custos-core`, `custos-scan`, and peers without OS I/O) already `cargo check` for Linux and Windows targets. `custos-platform` fails the build on non-macOS with `compile_error!` (REQ-OS-0004). That refusal is intentional. Do not replace it with stub adapters that pretend to list directories, observe processes, or move files.

## What exists today

| Surface | State |
|---|---|
| `apps/macos` | SwiftUI / AppKit shell |
| `crates/custos-platform` | macOS adapter only |
| Windows WinUI 3 shell | Not started |
| Linux GTK 4 shell | Not started |
| Non-macOS platform modules | Not present |

## Adapter contract checklist (future Windows port)

A real Windows adapter must implement the `ScanPlatform` surface used by `custos-scan` (see `crates/custos-scan`), with honest gaps instead of silent success:

| Capability | Contract |
|---|---|
| `prepare_root` | Open a user-granted root without following nested reparse points in a way that escapes the grant; label a root that is itself a reparse point if followed once |
| `list` | Metadata-only directory pages; cancellable; bounded; no content reads by default |
| `volume` | Capacity / free-space facts the OS actually exposes; unknown when not |
| `processes` | Observation limited to what the product is allowed to know (executable names for supported agents); failure must be visible |
| `host` | OS and machine facts needed for capability reporting |
| `capabilities` | Advertise what this OS build can and cannot do; cleanup actions stay unavailable until that class is qualified on this OS |
| Containment | Refuse path escape from the granted root; if the kernel or API cannot enforce it, report a coverage gap and do not scan |
| Identity | NTFS file identity suitable for later P5 binding; Cloud Files / placeholders stay **read-only** until P8 qualifies them |
| Custody (later) | Same-volume identity-bound move/restore only after P4–P6 for a named class on Windows; no purge in the first automation story |

Shell expectations for Windows (not built): C++/WinRT, WinUI 3, Windows App SDK, consume `custos.h` through `extern "C"`, Authenticode and signed MSI/EXE only after a Windows packaging gate analogous to Mac P9.

Linux follows the same `ScanPlatform` honesty rules with GTK 4 / libadwaita, `openat2` with `RESOLVE_NO_SYMLINKS` and `RESOLVE_BENEATH` where available, bind-mount and inode identity qualified before parity claims, and DEB/RPM (AppImage where appropriate) only after that OS packaging gate.

## Owner-blocked before implementation

- Decision to start the Windows adapter and shell
- P8 protocol for NTFS / reparse / Cloud Files labeling
- Signing and packaging identity for that OS
- No requirement here authorizes stubs, mocks, or empty `compile_error`-free modules that look like adapters
