import CustosCore
import Darwin
import Foundation

public enum VolumeProbe {
    public static func read(path: String) -> VolumeReading {
        var statistics = statfs()
        guard statfs(path, &statistics) == 0 else {
            return VolumeReading(
                availableBytes: nil,
                totalBytes: nil,
                fileSystem: nil,
                failure: "Volume capacity could not be read (system code \(errno))."
            )
        }
        let block = UInt64(statistics.f_bsize)
        let fileSystem = withUnsafeBytes(of: statistics.f_fstypename) { buffer -> String? in
            guard let base = buffer.baseAddress?.assumingMemoryBound(to: CChar.self) else { return nil }
            return String(validatingCString: base)
        }
        return VolumeReading(
            availableBytes: statistics.f_bavail * block,
            totalBytes: statistics.f_blocks * block,
            fileSystem: fileSystem,
            failure: nil
        )
    }
}

public enum HostProbe {
    public static func current() -> HostFacts {
        let version = ProcessInfo.processInfo.operatingSystemVersion
        let versionText = "\(version.majorVersion).\(version.minorVersion).\(version.patchVersion)"
        var systemInfo = utsname()
        uname(&systemInfo)
        let architecture = withUnsafeBytes(of: systemInfo.machine) { buffer -> String in
            guard let base = buffer.baseAddress?.assumingMemoryBound(to: CChar.self) else { return "unknown" }
            return String(validatingCString: base) ?? "unknown"
        }
        return HostFacts(
            operatingSystemVersion: versionText,
            architecture: architecture,
            physicalMemoryBytes: sysctlInteger("hw.memsize"),
            modelIdentifier: sysctlString("hw.model")
        )
    }

    private static func sysctlInteger(_ name: String) -> UInt64? {
        var value: UInt64 = 0
        var size = MemoryLayout<UInt64>.size
        guard sysctlbyname(name, &value, &size, nil, 0) == 0 else { return nil }
        return value
    }

    private static func sysctlString(_ name: String) -> String? {
        var size = 0
        guard sysctlbyname(name, nil, &size, nil, 0) == 0, size > 1 else { return nil }
        var buffer = [CChar](repeating: 0, count: size)
        guard sysctlbyname(name, &buffer, &size, nil, 0) == 0 else { return nil }
        let bytes = buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }
        return String(validating: bytes, as: UTF8.self)
    }
}

public enum ProcessNameProbe {
    /// Reads executable names only. Command-line arguments are not collected.
    public static func relevantNames() -> ProcessObservation {
        var managementInformation = [CTL_KERN, KERN_PROC, KERN_PROC_ALL, 0]
        var size = 0
        if sysctl(&managementInformation, u_int(managementInformation.count), nil, &size, nil, 0) != 0 || size == 0 {
            return ProcessObservation(claudeNameObserved: false, codexNameObserved: false, failed: true)
        }
        let count = size / MemoryLayout<kinfo_proc>.stride
        var processes = [kinfo_proc](repeating: kinfo_proc(), count: max(count, 1))
        let copied = processes.withUnsafeMutableBytes { buffer -> Int32 in
            sysctl(&managementInformation, u_int(managementInformation.count), buffer.baseAddress, &size, nil, 0)
        }
        guard copied == 0 else {
            return ProcessObservation(claudeNameObserved: false, codexNameObserved: false, failed: true)
        }
        let liveCount = size / MemoryLayout<kinfo_proc>.stride
        var claude = false
        var codex = false
        for process in processes.prefix(liveCount) {
            let name = commandName(process.kp_proc.p_comm).lowercased()
            if name == "claude" { claude = true }
            if name == "codex" { codex = true }
            if claude && codex { break }
        }
        return ProcessObservation(claudeNameObserved: claude, codexNameObserved: codex, failed: false)
    }

    private static func commandName(_ command: (CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar, CChar)) -> String {
        withUnsafePointer(to: command) { pointer in
            pointer.withMemoryRebound(to: CChar.self, capacity: 17) { cString in
                String(validatingCString: cString) ?? ""
            }
        }
    }
}
