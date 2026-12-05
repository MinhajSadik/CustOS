# Benchmarks (RA-10 / N01–N05)

Harnesses used for the read-only alpha timing tables in `docs/requirements.md` section 29.

## Warm scan protocol (runnable without elevated privileges)

```sh
python3 benchmarks/make_tree.py /private/tmp/custos-bench-tree
cargo build --release -p custos-bench --manifest-path benchmarks/rust-harness/Cargo.toml
python3 benchmarks/run_scan_bench.py \
  --rust target/release/rust-scan \
  20 \
  /private/tmp/custos-bench-tree
```

Optional cancel series:

```sh
python3 benchmarks/run_scan_bench.py \
  --rust target/release/rust-scan \
  20 \
  /private/tmp/custos-bench-tree \
  20
```

Swift 0.1 comparison (when a baseline binary exists):

```sh
python3 benchmarks/run_scan_bench.py \
  path/to/swift-scan \
  target/release/rust-scan \
  20 \
  /private/tmp/custos-bench-tree
```


Launch and idle probe (packaged app):

```sh
./scripts/isolated-run.sh swift benchmarks/app_probe.swift build/Custos.app/Contents/MacOS/Custos
```

Warm results on the development Mac are recorded in section 29. They are not the reference-machine protocol (REQ-PERF-0003).

## Cold-cache runs (blocked without owner sudo)

Cold N03 samples need a flushed file-system cache. On macOS that step is `sudo purge`, which only the owner can run. Do not invent a substitute flush. Until purge is authorized:

- Keep thresholds provisional.
- Record warm-only series with the commands above.
- Do not claim cold p95 or N03 cold compliance.

## Reference hardware (blocked until available)

RA-10 and P10 also need 20 cold and 20 warm runs on the documented reference machine (8 GiB Apple silicon, macOS 26.0) plus a current Mac. That hardware is not available to engineering automation. Do not claim reference-hardware numbers from the development Mac alone.

## What stays open

| Gap | Why |
|---|---|
| Cold-cache protocol | Needs owner `sudo purge` |
| Reference 8 GiB machine | Hardware not available |
| P2 UI load / input latency | Not measured; launch and offscreen pane render only |
| P3 shared-block peers, snapshots, online-only placeholders | Labels flag may-share; peer attribution and placeholders untested |
