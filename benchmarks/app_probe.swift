import CoreGraphics
import Darwin
import Foundation

struct ProcessSample {
    var footprint: UInt64
    var resident: UInt64
    var cpuNanoseconds: UInt64
}

func realHomeDirectory() -> String {
    guard let entry = getpwuid(getuid()), let directory = entry.pointee.pw_dir else { return NSHomeDirectory() }
    return String(cString: directory)
}

func settingsFingerprint() -> [String] {
    let root = realHomeDirectory() + "/Library/Application Support/Custos"
    var lines: [String] = []
    var paths = [root]
    if let enumerator = FileManager.default.enumerator(atPath: root) {
        for case let relative as String in enumerator {
            paths.append(root + "/" + relative)
        }
    }
    for path in paths.sorted() {
        var info = stat()
        if lstat(path, &info) == 0 {
            lines.append("\(path) \(info.st_ino) \(info.st_mtimespec.tv_sec).\(info.st_mtimespec.tv_nsec) \(info.st_size) \(info.st_mode)")
        } else {
            lines.append("\(path) absent")
        }
    }
    return lines
}

func makeSandbox() throws -> URL {
    let sandbox = FileManager.default.temporaryDirectory.appendingPathComponent("custos-probe-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: sandbox.appendingPathComponent("home"), withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: sandbox.appendingPathComponent("state"), withIntermediateDirectories: true)
    return sandbox
}

func uptimeNanoseconds() -> UInt64 {
    clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
}

func timebase() -> (UInt64, UInt64) {
    var info = mach_timebase_info_data_t()
    mach_timebase_info(&info)
    return (UInt64(info.numer), UInt64(info.denom))
}

func sample(_ pid: pid_t) -> ProcessSample? {
    var info = rusage_info_v4()
    let status = withUnsafeMutablePointer(to: &info) { pointer in
        pointer.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { rebound in
            proc_pid_rusage(pid, RUSAGE_INFO_V4, rebound)
        }
    }
    guard status == 0 else { return nil }
    let (numer, denom) = timebase()
    let cpu = (info.ri_user_time + info.ri_system_time) * numer / denom
    return ProcessSample(footprint: info.ri_phys_footprint, resident: info.ri_resident_size, cpuNanoseconds: cpu)
}

func hasWindow(_ pid: pid_t) -> Bool {
    guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else {
        return false
    }
    for window in list {
        guard let owner = window[kCGWindowOwnerPID as String] as? Int32, owner == pid,
              let layer = window[kCGWindowLayer as String] as? Int, layer == 0,
              let bounds = window[kCGWindowBounds as String] as? [String: Any],
              let width = bounds["Width"] as? Double, width > 300
        else { continue }
        return true
    }
    return false
}

func launch(_ executable: String, environment: [String: String]) throws -> (Process, UInt64?) {
    let process = Process()
    if let architecture = ProcessInfo.processInfo.environment["PROBE_ARCH"], !architecture.isEmpty {
        process.executableURL = URL(fileURLWithPath: "/usr/bin/arch")
        process.arguments = ["-" + architecture, executable]
    } else {
        process.executableURL = URL(fileURLWithPath: executable)
    }
    process.environment = ProcessInfo.processInfo.environment.merging(environment) { _, new in new }
    process.standardOutput = FileHandle.nullDevice
    process.standardError = FileHandle.nullDevice
    let started = uptimeNanoseconds()
    try process.run()
    let deadline = started + 20_000_000_000
    while uptimeNanoseconds() < deadline {
        if hasWindow(process.processIdentifier) {
            return (process, uptimeNanoseconds() - started)
        }
        usleep(2_000)
    }
    return (process, nil)
}

func stop(_ process: Process) {
    process.terminate()
    process.waitUntilExit()
}

func percentile(_ values: [Double], _ fraction: Double) -> Double {
    let sorted = values.sorted()
    let rank = max(0, Int((fraction * Double(sorted.count)).rounded(.up)) - 1)
    return sorted[min(rank, sorted.count - 1)]
}

let arguments = CommandLine.arguments
guard arguments.count >= 5 else {
    FileHandle.standardError.write(Data("usage: app-probe EXECUTABLE LAUNCHES SETTLE_SECONDS IDLE_SECONDS [KEY=VALUE...]\n".utf8))
    exit(2)
}
let executable = arguments[1]
let launches = Int(arguments[2]) ?? 0
let settle = UInt32(arguments[3]) ?? 10
let idle = UInt32(arguments[4]) ?? 60
let sandbox = try makeSandbox()
var environment: [String: String] = [
    "HOME": sandbox.appendingPathComponent("home").path,
    "CFFIXED_USER_HOME": sandbox.appendingPathComponent("home").path,
    "CUSTOS_STATE_DIR": sandbox.appendingPathComponent("state").path,
    "CUSTOS_TEST_ISOLATION": "1",
]
let fingerprintBefore = settingsFingerprint()
for pair in arguments.dropFirst(5) {
    let parts = pair.split(separator: "=", maxSplits: 1).map(String.init)
    if parts.count == 2 { environment[parts[0]] = parts[1] }
}

var windowTimes: [Double] = []
var failures = 0
for _ in 0..<launches {
    let (process, elapsed) = try launch(executable, environment: environment)
    if let elapsed {
        windowTimes.append(Double(elapsed) / 1_000_000)
    } else {
        failures += 1
    }
    stop(process)
    usleep(400_000)
}

var idleReport: [String: Any] = [:]
if idle > 0 {
    let (process, elapsed) = try launch(executable, environment: environment)
    if elapsed != nil {
        sleep(settle)
        let first = sample(process.processIdentifier)
        let firstAt = uptimeNanoseconds()
        sleep(idle)
        let second = sample(process.processIdentifier)
        let secondAt = uptimeNanoseconds()
        if let first, let second {
            let wall = Double(secondAt - firstAt)
            idleReport = [
                "settleSeconds": settle,
                "idleSeconds": idle,
                "footprintBytesAfterSettle": first.footprint,
                "footprintBytesAtEnd": second.footprint,
                "residentBytesAfterSettle": first.resident,
                "residentBytesAtEnd": second.resident,
                "idleCpuPercentOfOneCore": Double(second.cpuNanoseconds - first.cpuNanoseconds) / wall * 100,
            ]
        }
    }
    stop(process)
}

let fingerprintAfter = settingsFingerprint()
try? FileManager.default.removeItem(at: sandbox)
let settingsUnchanged = fingerprintBefore == fingerprintAfter

var report: [String: Any] = [
    "realSettingsUnchanged": settingsUnchanged,
    "executable": executable,
    "launches": launches,
    "windowFailures": failures,
    "windowMs": windowTimes.map { ($0 * 100).rounded() / 100 },
]
if !windowTimes.isEmpty {
    report["windowMsMedian"] = percentile(windowTimes, 0.5)
    report["windowMsP95"] = percentile(windowTimes, 0.95)
}
if !idleReport.isEmpty { report["idle"] = idleReport }
let data = try JSONSerialization.data(withJSONObject: report, options: [.sortedKeys, .prettyPrinted])
FileHandle.standardOutput.write(data)
FileHandle.standardOutput.write(Data("\n".utf8))
if !settingsUnchanged {
    FileHandle.standardError.write(Data("app-probe: the real Custos settings folder changed during the run\n".utf8))
    exit(3)
}
