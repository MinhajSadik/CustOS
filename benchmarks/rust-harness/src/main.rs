#![allow(unsafe_code)]

use std::mem::MaybeUninit;
use std::process::ExitCode;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use custos_core::{CoverageGap, ScanBudget};
use custos_platform::MacPlatform;
use custos_scan::{CancelToken, scan};
use serde_json::json;

fn milliseconds(value: libc::timeval) -> f64 {
    value.tv_sec as f64 * 1000.0 + f64::from(value.tv_usec) / 1000.0
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() != 2 && arguments.len() != 3 {
        eprintln!("usage: rust-scan ROOT [CANCEL_AFTER_MS]");
        return ExitCode::from(2);
    }
    let root = arguments[1].clone();
    let cancel_after = arguments.get(2).and_then(|value| value.parse::<u64>().ok());
    let cancel = CancelToken::new();
    let requested_at = Mutex::new(None::<Instant>);
    let started = Instant::now();
    let (snapshot, finished) = thread::scope(|scope| {
        if let Some(delay) = cancel_after {
            let cancel = cancel.clone();
            let requested_at = &requested_at;
            scope.spawn(move || {
                thread::sleep(Duration::from_millis(delay));
                if let Ok(mut slot) = requested_at.lock() {
                    *slot = Some(Instant::now());
                }
                cancel.request();
            });
        }
        let repeat = std::env::var("RUST_SCAN_REPEAT")
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(1);
        let platform = MacPlatform::new();
        let budget = ScanBudget::read_only_default();
        let mut snapshot = scan(&platform, &root, budget, &cancel, &mut |_| {});
        for _ in 1..repeat {
            snapshot = scan(&platform, &root, budget, &cancel, &mut |_| {});
        }
        (snapshot, Instant::now())
    });
    let cancel_latency = requested_at
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .map(|requested| finished.saturating_duration_since(requested).as_secs_f64() * 1000.0);
    let mut usage = MaybeUninit::<libc::rusage>::zeroed();
    let usage = unsafe {
        libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr());
        usage.assume_init()
    };
    let report = json!({
        "implementation": "rust-0.2.0",
        "wallMs": finished.duration_since(started).as_secs_f64() * 1000.0,
        "visitedEntries": snapshot.visited_entries,
        "complete": snapshot.is_complete(),
        "cancelled": snapshot.gaps.contains(&CoverageGap::Cancelled),
        "gapCount": snapshot.gaps.len(),
        "findings": snapshot.findings.len(),
        "agents": snapshot.agents.len(),
        "regularNames": snapshot.totals.regular_names,
        "namedLogicalBytes": snapshot.totals.named_logical_bytes,
        "uniqueLogicalBytes": snapshot.totals.unique_logical_bytes,
        "uniqueAllocatedBytes": snapshot.totals.unique_allocated_bytes,
        "peakDirectoryWorkers": snapshot.peak_directory_workers,
        "cancelLatencyMs": cancel_latency,
        "maxResidentBytes": usage.ru_maxrss,
        "userCpuMs": milliseconds(usage.ru_utime),
        "systemCpuMs": milliseconds(usage.ru_stime),
    });
    println!("{report}");
    ExitCode::SUCCESS
}
