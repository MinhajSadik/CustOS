import CustosCore
import CustosSession
import Darwin
import Dispatch
import Foundation
import Synchronization

let stopRequested = Atomic<Bool>(false)
let cancelRequestedAt = Atomic<UInt64>(0)

func monotonicNanoseconds() -> UInt64 {
    clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
}

func milliseconds(_ value: timeval) -> Double {
    Double(value.tv_sec) * 1000 + Double(value.tv_usec) / 1000
}

let arguments = CommandLine.arguments
guard arguments.count == 2 || arguments.count == 3 else {
    FileHandle.standardError.write(Data("usage: swift-scan ROOT [CANCEL_AFTER_MS]\n".utf8))
    exit(2)
}
let root = arguments[1]
let cancelAfter = arguments.count == 3 ? Int(arguments[2]) : nil

if let cancelAfter {
    DispatchQueue.global().asyncAfter(deadline: .now() + .milliseconds(cancelAfter)) {
        cancelRequestedAt.store(monotonicNanoseconds(), ordering: .sequentiallyConsistent)
        stopRequested.store(true, ordering: .sequentiallyConsistent)
    }
}

let started = monotonicNanoseconds()
let snapshot = await SessionScanner().scan(
    rootPath: root,
    shouldStop: { stopRequested.load(ordering: .relaxed) }
)
let finished = monotonicNanoseconds()

var usage = rusage()
getrusage(RUSAGE_SELF, &usage)
let requested = cancelRequestedAt.load(ordering: .sequentiallyConsistent)
let cancelLatency: Double? = requested == 0 ? nil : Double(finished &- requested) / 1_000_000

let report: [String: Any] = [
    "implementation": "swift-006f3c1",
    "wallMs": Double(finished - started) / 1_000_000,
    "visitedEntries": snapshot.visitedEntries,
    "complete": snapshot.isComplete,
    "cancelled": snapshot.gaps.contains(.cancelled),
    "gapCount": snapshot.gaps.count,
    "findings": snapshot.findings.count,
    "agents": snapshot.agents.count,
    "regularNames": snapshot.totals.regularNames,
    "namedLogicalBytes": snapshot.totals.namedLogicalBytes,
    "uniqueLogicalBytes": snapshot.totals.uniqueLogicalBytes,
    "uniqueAllocatedBytes": snapshot.totals.uniqueAllocatedBytes,
    "peakDirectoryWorkers": snapshot.peakDirectoryWorkers,
    "cancelLatencyMs": cancelLatency as Any,
    "maxResidentBytes": usage.ru_maxrss,
    "userCpuMs": milliseconds(usage.ru_utime),
    "systemCpuMs": milliseconds(usage.ru_stime),
]
let data = try JSONSerialization.data(withJSONObject: report.compactMapValues { $0 is NSNull ? nil : $0 }, options: [.sortedKeys])
FileHandle.standardOutput.write(data)
FileHandle.standardOutput.write(Data("\n".utf8))
