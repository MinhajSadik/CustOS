# Custos

Custos is a local-first desktop application for seeing what is using disk space and which supported AI-agent files are present. It does not require an account. The current build inventories folders you choose. It does not move or delete files.

The approved longer-term direction, recorded on 5 December 2026 in [docs/requirements.md](docs/requirements.md) section 39, adds qualified cleanup, AI-agent and developer cleanup, application inventory, a storage analyzer, background and permission reporting, and recoverable automation. Those capabilities are not in this build. The Mac window still uses the system appearance. No separate visual design is approved.

Custos is built as a shared Rust core with a native user interface on each operating system. The macOS app is SwiftUI and AppKit and calls the core through a small C interface. Windows (WinUI 3) and Linux (GTK 4) shells are planned on the same core.

Product requirements, architecture decisions, evidence, and the roadmap are in [docs/requirements.md](docs/requirements.md). That is the only requirements document.

## Layout

| Path | Contents |
|---|---|
| `crates/custos-core` | Domain model, rules, and the read-only cleanup plan. No I/O. |
| `crates/custos-scan` | Bounded, cancellable scan coordinator. |
| `crates/custos-platform` | macOS adapter (directory listing, volume, host, and process probes). |
| `crates/custos-store` | SQLite settings store and the one-time import of the 0.1 `state.json`. |
| `crates/custos-session` | Application service shared by every native shell. |
| `crates/custos-ffi` | C interface (`include/custos.h`) built as a static library. |
| `crates/custos-cli` | Read-only `custos` command-line tool. |
| `apps/macos` | Swift package with the SwiftUI app, the Swift bridge, and their tests. |
| `benchmarks` | Benchmark tree generator, scan and app-launch harnesses, and the Stage 0 probes. |
| `fuzz` | cargo-fuzz targets. |

## Requirements

- macOS 26 or later with Xcode 27.2 (Swift 6.4).
- Rust from [rustup](https://rustup.rs). `rust-toolchain.toml` pins Rust 1.100.1 and installs it on first use. If `cargo` is not on your `PATH`, the scripts also look in `~/.cargo/bin`.
- Optional tools: `cargo install --locked cbindgen cargo-nextest cargo-deny cargo-audit cargo-fuzz`, and a nightly toolchain for fuzzing.

## Test

```sh
cargo nextest run --workspace
```

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

```sh
./scripts/build-core-macos.sh debug host
```

```sh
swift test --package-path apps/macos
```

`cargo test --workspace` works without cargo-nextest. The core build script must run before `swift test`, because the Swift package links the Rust static library through `apps/macos/Frameworks/CustosCoreFFI.xcframework`.

### Keep tests away from your real settings

Every `cargo` command sets `CUSTOS_TEST_ISOLATION=1` through `.cargo/config.toml`. With it set, the settings store refuses any folder under `Library/Application Support/Custos`, whatever the letter case, relative form, `..`, or symlink used to reach it.

Start a built app, a benchmark, or a migration check through `scripts/isolated-run.sh`. It runs the command with a disposable home and settings folder (`HOME`, `CFFIXED_USER_HOME`, and `CUSTOS_STATE_DIR`), checks your real settings folder before and after, and exits with status 3 if it changed:

```sh
./scripts/isolated-run.sh build/Custos.app/Contents/MacOS/Custos
```

Set `CUSTOS_KEEP_SANDBOX=1` to keep the disposable folder afterwards. Setting `HOME` alone is not enough, because it does not move a Mac app's Application Support folder; `CFFIXED_USER_HOME` does. Set `CUSTOS_KEEP_HOME=1` to redirect only the settings folder and keep your home folder; the owner check does this because the system folder picker does not open in an app whose home is redirected.

### Offline check

```sh
./scripts/verify-offline.sh /private/tmp/custos-bench-tree
```

After a package build and `cargo build --release -p custos-cli`, this checks that the app and the CLI import no networking symbols and link no networking framework, that the no-network sandbox profile is enforced on this Mac, and that a scan of the given folder completes with IP networking denied. It then runs the same scan under a profile that kills the process on its first IP connection, IP bind, or DNS lookup, after checking that the profile kills two network controls, so a pass shows that the scan did not try to use the network, not only that it worked without it. It fails if any inspection tool fails. It does not capture live network traffic.

### Owner check

```sh
./scripts/owner-check.sh
```

Some checks need a person: the folder picker (it runs in a separate system process), the menu bar item, and VoiceOver. This script starts the packaged app with empty isolated settings and disposable test folders under `build/owner-check/`, prints numbered steps, and when you quit Custos from its menu bar icon it checks the saved settings and the app's lifecycle log for each step and asks you to confirm what only you can see. The script refuses to start while Custos is running. The Custos window can open behind Terminal; if you do not see it, click the drive icon in the menu bar, then Open Custos. Do not open Custos from the Dock, Finder, or Spotlight during the check, because that starts a second copy that uses your real settings. Ctrl-C ends the check early and the remaining steps count as not done. Your real settings folder is not used, and the run fails if it changes. Your home folder is not redirected, so macOS can save the window position and the picker's last folder in Custos's preferences. Custos runs under a sandbox profile that kills it on its first IP connection, IP bind, or DNS lookup, after the script checks that the profile kills two network controls; the folder picker runs in a separate system process that the profile does not cover.

The app writes quit and shutdown events to the unified log:

```sh
log show --predicate 'subsystem == "local.custos.macos"' --last 10m
```

## Build a local app

```sh
./packaging/macos/package-app.sh
```

```sh
open build/Custos.app
```

The script builds a universal (Apple silicon and Intel) release of the core and the app and applies a local ad-hoc signature so the bundle can open. It is not Developer ID signed, notarized, or ready to distribute. The deployment target is macOS 26.

Closing the window keeps Custos running in the menu bar. Open the window again from the menu bar item, the Window menu, or the Dock; it shows the same folders and scan results. Quit Custos from the menu bar item or with Command-Q. A running scan is cancelled, and the app waits up to three seconds for it to finish before exiting. Custos never scans in the background on its own.

The Cleanup section is a read-only preview. Exclude hides one item; Exclude Class hides every finding of the selected finding's kind, in this folder or, if you choose it, in all folders. Exclusions only hide rows from the preview: storage totals and the inventory still include them, protected items stay protected, and nothing becomes removable. Settings lists class exclusions with a Remove button. The preview status says which scan it matches and whether it is complete, partial, or outdated, for example after the folder's permissions or access control list changed or it was replaced. The Overview and the menu bar status line also say when the results are outdated. Custos does not watch folders, so changes inside a folder appear only after the next scan; Check Again re-reads the folder and agent processes without rescanning.

Settings are stored in `~/Library/Application Support/Custos/custos.sqlite3` (schema 2; earlier builds refuse to open it and leave it unchanged). On first launch, settings from Custos 0.1 (`state.json` in the same folder) are imported once; `state.json` is only read and is left in place, so deleting `custos.sqlite3` imports it again. Set `CUSTOS_STATE_DIR` to an absolute path to use a different folder; for tests and experiments use `scripts/isolated-run.sh` instead, which also checks that the real folder did not change.

## Command line

```sh
cargo run -p custos-cli --release -- scan ~/Projects
```

`custos scan PATH --json` prints the scan and the read-only cleanup preview as JSON. `--exclude-class FINDING_KIND` (for example `--exclude-class packageOrBuildDirectory`) hides a class from the preview; names are the stable identifiers in the JSON `kind` field, not display titles. `custos info` prints the build and host facts. The tool never changes files, and it exits with failure when the folder could not be scanned at all.

A scan reports logical, unique, and allocated bytes, plus two APFS facts per unique file: the bytes no clone or snapshot shares (unshared allocated bytes) and whether the file may share blocks. When the volume does not report them, the count of unreported files is shown next to the value. None of these numbers is space Custos can reclaim. Items whose names or layout match source control, credentials, databases, Claude Code or Codex state, linked Git worktrees, Time Machine and `.bak` backups, or iCloud, Dropbox, OneDrive, and other cloud-storage folders are marked protected with a reason. Nothing can be cleaned up in this build.

## Benchmarks

```sh
python3 benchmarks/make_tree.py /private/tmp/custos-bench-tree
```

```sh
cargo build --release -p custos-bench
```

```sh
python3 benchmarks/run_scan_bench.py SWIFT_BASELINE_BINARY target/release/rust-scan 10 /private/tmp/custos-bench-tree
```

The Swift baseline binary is built from the 0.1 sources with `benchmarks/swift-baseline/build.sh`. App launch and idle use `benchmarks/app_probe.swift` (`app-probe EXECUTABLE LAUNCHES SETTLE_SECONDS IDLE_SECONDS`), which isolates every launch the same way as `scripts/isolated-run.sh`. Results and their limits are recorded in section 29 of the requirements.
