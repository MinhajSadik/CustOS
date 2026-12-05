# Custos

Custos is a local-first desktop application for seeing what is using disk space and which supported AI-agent files are present. It does not require an account. The current build inventories folders you choose. Under DEC-SAFE-003, Go build-cache trim entries can be moved into recoverable same-volume custody through the Mac Cleanup window, session, CLI, or C ABI (verified on temp GOCACHE fixtures). Settings lists held custody items and restore. Purge and unattended cleanup are not in this build. A live move of the owner's real `GOCACHE` stays deferred.

The approved longer-term direction, recorded on 5 December 2026 in [docs/requirements.md](docs/requirements.md) section 39, adds broader qualified cleanup, AI-agent and developer cleanup, application inventory, a storage analyzer, background and permission reporting, and recoverable automation. Those capabilities beyond the gated Go path are not in this build. The Mac window still uses the system appearance. No separate visual design is approved.

Custos is built as a shared Rust core with a native macOS UI (SwiftUI and AppKit) that calls the core through a small C interface. Windows (WinUI 3) and Linux (GTK 4) shells are planned later on the same core (REQ-OS-0100 then REQ-OS-0200); they are not in this tree. `custos-platform` is macOS-only today.

Product requirements, architecture decisions, evidence, and the roadmap are in [docs/requirements.md](docs/requirements.md). That is the only requirements document. Platform port checklist: [docs/platforms.md](docs/platforms.md).

## Layout

| Path | Contents |
|---|---|
| `crates/custos-core` | Domain model, rules, and the cleanup plan. No I/O. |
| `crates/custos-scan` | Bounded, cancellable scan coordinator. |
| `crates/custos-platform` | macOS-only adapter (directory listing, volume, host, process probes, custody rename). Other OS targets fail at compile time until a real adapter exists. |
| `crates/custos-store` | SQLite settings store, one-time import of the 0.1 `state.json`, and the disposable custody journal. |
| `crates/custos-session` | Application service shared by every native shell, including gated Go custody. |
| `crates/custos-ffi` | C interface (`include/custos.h`) built as a static library. |
| `crates/custos-cli` | `custos` command-line tool (scan, move, restore, custody). |
| `apps/macos` | Swift package with the SwiftUI app, the Swift bridge, and their tests. |
| `docs/platforms.md` | Windows-then-Linux port order and adapter contract checklist (documentation only). |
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
./scripts/verify-offline.sh --guide
./scripts/verify-offline-ui.sh
```

After a package build and `cargo build --release -p custos-cli`, `verify-offline.sh` checks that the app and the CLI import no networking symbols and link no networking framework, that the no-network sandbox profile is enforced on this Mac, and that a scan of the given folder completes with IP networking denied. It then runs the same scan under a profile that kills the process on its first IP connection, IP bind, or DNS lookup, after checking that the profile kills two network controls, so a pass shows that the scan did not try to use the network, not only that it worked without it. It fails if any inspection tool fails. It does not capture live network traffic.

`--guide` prints RA-1 UI-flow guidance under network-kill without the system folder picker, and what still cannot be automated (DEC-PROD-011). `verify-offline-ui.sh` seeds disposable grants through the CLI under the kill profile and prints the remaining window/app-menu steps; `--launch` starts the packaged app on that seeded state, and `--launch --observe` also samples `nettop` for the Custos process. VoiceOver, Menu Bar item click, `NSOpenPanel`, packet capture, and a clean account with networking disabled stay unverified.

### Owner check (optional)

```sh
./scripts/owner-check.sh
```

Optional. On 5 December 2026 the owner decided not to run this interactive check (DEC-PROD-011 in `docs/requirements.md`). It is not required for continuing engineering. The script remains for anyone who later wants to verify the system folder picker, the menu bar item, and VoiceOver by hand. Those person-driven passes stay unverified until someone runs it.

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

The script builds a universal (Apple silicon and Intel) release of the core and the app and applies a local ad-hoc signature so the bundle can open. It is not Developer ID signed, notarized, or ready to distribute. There is no DMG/PKG or update channel in this tree. Distribution blockers and the P9 checklist are in [packaging/macos/DISTRIBUTE.md](packaging/macos/DISTRIBUTE.md) and [docs/requirements.md](docs/requirements.md) section 32. The deployment target is macOS 26.

Closing the window keeps Custos running in the menu bar. Open the window again from the menu bar item, the Window menu, or the Dock; it shows the same folders and scan results. Quit Custos from the menu bar item or with Command-Q. A running scan is cancelled, and the app waits up to three seconds for it to finish before exiting. Custos never scans in the background on its own.

The Cleanup section is a preview that never authorizes execution by itself. Go trim-eligible findings offer a Move button when the preview is current; Move binds identity at action time and shows per-item outcomes (moved, skipped, refused). If the folder identity, permissions, or observed Go activity invalidates the preview, Cleanup says to scan again and Move stays disabled. Exclude hides one item; Exclude Class hides every finding of the selected finding's kind, in this folder or, if you choose it, in all folders. Exclusions only hide rows from the preview: storage totals and the inventory still include them, and protected items stay protected. Settings lists class exclusions, held custody items with their custody path and update time, and Restore. Restore never overwrites; an occupied identical destination keeps custody and reports that honestly. This build does not expire or purge custody. The preview status says which scan it matches and whether it is complete, partial, or outdated. Custos does not watch folders, so changes inside a folder appear only after the next scan; Check Again re-reads the folder and agent processes without rescanning.

Settings are stored in `~/Library/Application Support/Custos/custos.sqlite3` (schema 2; earlier builds refuse to open it and leave it unchanged). The disposable custody journal lives beside it under `custody-journal/` and held files under `custody/{grant_id}/` (not merged into the settings database). On first launch, settings from Custos 0.1 (`state.json` in the same folder) are imported once; `state.json` is only read and is left in place. Set `CUSTOS_STATE_DIR` to an absolute path to use a different folder; for tests and experiments use `scripts/isolated-run.sh` instead.

Controlled GOCACHE custody verification (never touches the owner's live cache by default):

```sh
./scripts/verify-gocache-custody.sh
```

Live owner `GOCACHE` verification stays deferred. `./scripts/verify-gocache-custody.sh live-help` prints the consent-gated procedure; the script refuses a live move even when consent env is set until an in-session owner decision is recorded.

## Command line

Install once:

```sh
./scripts/install-cli.sh
```

That puts `custos` on your `PATH` (`~/.cargo/bin`). Settings default to `~/Library/Application Support/Custos` (or `CUSTOS_STATE_DIR` / `--state-dir`).

```sh
custos scan                 # whole Mac from / (metadata only; partial where access is denied)
custos scan ~/Projects      # one folder
custos move                 # move every currently executable Go trim entry
custos custody              # list held items
custos restore              # restore every held item that can be restored
custos info
```

Optional: `--json`, a finding path/id after `move`, or an item id after `restore`. `--exclude-class FINDING_KIND` on `scan` uses stable JSON kind names (for example `packageOrBuildDirectory`).

Moves are same-volume only, bind to device/inode/size/mtime, and never purge. A full-Mac scan hits the entry budget quickly and reports partial coverage honestly.

A scan reports logical, unique, and allocated bytes, plus two APFS facts per unique file: the bytes no clone or snapshot shares (unshared allocated bytes) and whether the file may share blocks. A custody move alone does not free space. Items whose names or layout match source control, credentials, databases, Claude Code or Codex state, linked Git worktrees, Time Machine and `.bak` backups, or iCloud, Dropbox, OneDrive, and other cloud-storage folders are marked protected with a reason.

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
