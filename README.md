# Custos

Custos is a local-first desktop application for seeing what is using disk space and which supported AI-agent files are present. It does not require an account. The current build inventories folders you choose. It does not move or delete files.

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

## Build a local app

```sh
./packaging/macos/package-app.sh
```

```sh
open build/Custos.app
```

The script builds a universal (Apple silicon and Intel) release of the core and the app and applies a local ad-hoc signature so the bundle can open. It is not Developer ID signed, notarized, or ready to distribute. The deployment target is macOS 26.

Closing the window keeps Custos running in the menu bar. Open the window again from the menu bar item, the Window menu, or the Dock; it shows the same folders and scan results. Quit Custos from the menu bar item or with Command-Q. A running scan is cancelled and finishes before the app exits. Custos never scans in the background on its own.

Settings are stored in `~/Library/Application Support/Custos/custos.sqlite3`. On first launch, settings from Custos 0.1 (`state.json` in the same folder) are imported once; `state.json` is only read and is left in place, so deleting `custos.sqlite3` imports it again. Set `CUSTOS_STATE_DIR` to an absolute path to use a different folder, for example while testing.

## Command line

```sh
cargo run -p custos-cli --release -- scan ~/Projects
```

`custos scan PATH --json` prints the scan and the read-only cleanup preview as JSON. `custos info` prints the build and host facts. The tool never changes files.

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

The Swift baseline binary is built from the 0.1 sources with `benchmarks/swift-baseline/build.sh`. Results and their limits are recorded in section 29 of the requirements.
