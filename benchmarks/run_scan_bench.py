import json
import platform
import subprocess
import sys
from statistics import median


def percentile(values, fraction):
    ordered = sorted(values)
    rank = max(0, -(-int(fraction * len(ordered) * 1000) // 1000) - 1)
    return ordered[min(rank, len(ordered) - 1)]


def run(binary, tree, cancel_after):
    arguments = [binary, tree] + ([str(cancel_after)] if cancel_after is not None else [])
    return json.loads(subprocess.check_output(arguments, text=True))


def summarize(name, rows, tree, runs, cancel_after):
    def stats(key):
        values = [row[key] for row in rows if row.get(key) is not None]
        if not values:
            return None
        return {
            "median": round(median(values), 2),
            "p95": round(percentile(values, 0.95), 2),
            "min": round(min(values), 2),
            "max": round(max(values), 2),
        }

    cpu = [row["userCpuMs"] + row["systemCpuMs"] for row in rows]
    return {
        "implementation": rows[0]["implementation"],
        "visitedEntries": sorted({row["visitedEntries"] for row in rows}),
        "findings": sorted({row["findings"] for row in rows}),
        "uniqueAllocatedBytes": sorted({row["uniqueAllocatedBytes"] for row in rows}),
        "allComplete": all(row["complete"] for row in rows),
        "allCancelled": all(row["cancelled"] for row in rows),
        "wallMs": stats("wallMs"),
        "cpuMs": {"median": round(median(cpu), 2), "p95": round(percentile(cpu, 0.95), 2)},
        "maxResidentBytes": stats("maxResidentBytes"),
        "cancelLatencyMs": stats("cancelLatencyMs"),
        "wallSamples": [round(row["wallMs"], 2) for row in rows],
        "cache": "warm",
        "note": "Warm-only. Cold-cache runs need owner sudo purge; see benchmarks/README.md.",
    }


def usage():
    raise SystemExit(
        "usage: run_scan_bench.py SWIFT_BINARY RUST_BINARY RUNS TREE [CANCEL_AFTER_MS]\n"
        "       run_scan_bench.py --rust RUST_BINARY RUNS TREE [CANCEL_AFTER_MS]\n"
        "\n"
        "Warm protocol only. Cold-cache RA-10 needs sudo purge (owner) and reference hardware;\n"
        "see benchmarks/README.md. Do not claim cold or reference numbers from this harness alone."
    )


def main():
    if len(sys.argv) < 2:
        usage()
    if sys.argv[1] == "--rust":
        if len(sys.argv) < 5:
            usage()
        rust, runs, tree = sys.argv[2], int(sys.argv[3]), sys.argv[4]
        cancel_after = int(sys.argv[5]) if len(sys.argv) > 5 else None
        binaries = {"rust": rust}
    else:
        if len(sys.argv) < 5:
            usage()
        swift, rust, runs, tree = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
        cancel_after = int(sys.argv[5]) if len(sys.argv) > 5 else None
        binaries = {"swift": swift, "rust": rust}
    samples = {name: [] for name in binaries}
    for name, binary in binaries.items():
        run(binary, tree, cancel_after)
    for index in range(runs):
        order = list(binaries) if index % 2 == 0 else list(reversed(list(binaries)))
        for name in order:
            samples[name].append(run(binaries[name], tree, cancel_after))
    summary = {
        "tree": tree,
        "runs": runs,
        "cancelAfterMs": cancel_after,
        "machine": platform.machine(),
        "protocol": "warm",
        "coldCache": "not run; needs owner sudo purge",
        "referenceHardware": "not claimed by this harness",
        "results": {},
    }
    for name, rows in samples.items():
        summary["results"][name] = summarize(name, rows, tree, runs, cancel_after)
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
