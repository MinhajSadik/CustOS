import Foundation

public struct FileIdentity: Codable, Hashable, Sendable {
    public var device: UInt64
    public var inode: UInt64
}

public struct Reason: Codable, Hashable, Sendable {
    public var code: String
    public var detail: String
}

public enum LifecycleState: String, Codable, Hashable, Sendable {
    case retained
    case reviewRequired
    case activeHold
    case unknown
    case verifiedDisposable

    public var title: String {
        switch self {
        case .retained: "Protected"
        case .reviewRequired: "Review only"
        case .activeHold: "Active hold"
        case .unknown: "Unknown"
        case .verifiedDisposable: "Disposable"
        }
    }
}

public enum FindingKind: String, Codable, Hashable, Sendable, CaseIterable {
    case sourceControlDirectory
    case packageOrBuildDirectory
    case credentialFile
    case databaseFile
    case claudeDirectory
    case codexDirectory
    case copilotDirectory
    case claudeScratchpad
    case sourceControlLink
    case backup
    case syncRoot
    case goBuildCacheEntry
    case applicationCacheDirectory
    case homebrewCachePruneEntry

    public var classTitle: String {
        switch self {
        case .sourceControlDirectory: "Source control folders"
        case .packageOrBuildDirectory: "Package and build folders"
        case .credentialFile: "Credential files"
        case .databaseFile: "Database files"
        case .claudeDirectory: "Claude Code folders"
        case .codexDirectory: "Codex folders"
        case .copilotDirectory: "Copilot CLI folders"
        case .claudeScratchpad: "Claude Code scratchpads"
        case .sourceControlLink: "Source control link files"
        case .backup: "Backups"
        case .syncRoot: "Sync folders"
        case .goBuildCacheEntry: "Go build cache entries"
        case .applicationCacheDirectory: "Application cache folders"
        case .homebrewCachePruneEntry: "Homebrew cache prune entries"
        }
    }
}

public struct PlannedAction: Codable, Hashable, Sendable {
    public var kind: String
    public var reason: Reason?

    public var explanation: String {
        reason?.detail ?? "Move this item into recoverable custody on the same volume. A move does not free space."
    }

    public var isExecutable: Bool { kind == "move" }
}

public struct Finding: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var relativePath: String
    public var kind: FindingKind
    public var state: LifecycleState
    public var reasons: [Reason]
    public var itemCount: UInt64
    public var namedLogicalBytes: Int64
    public var namedAllocatedBytes: Int64
    public var allocationComplete: Bool
    public var sharedLink: Bool
    public var action: PlannedAction
    public var identity: FileIdentity
    public var ruleVersion: String

    public var displayPath: String { relativePath.isEmpty ? "(granted folder)" : relativePath }
}

public enum SnapshotCoverage: String, Codable, Hashable, Sendable {
    case none
    case complete
    case partial
}

public enum PreviewValidity: String, Codable, Hashable, Sendable {
    case noScan
    case current
    case outdated
}

public struct PreviewStatus: Codable, Hashable, Sendable {
    public static let notWatchedCode = "freshness.not-watched"

    public var snapshotId: UInt64?
    public var scannedAtMs: Int64?
    public var coverage: SnapshotCoverage
    public var validity: PreviewValidity
    public var reasons: [Reason]
    public var previewRevision: UInt64
    public var checkedAtMs: Int64
    public var executionEligible: Bool
    public var executionReason: Reason

    public var scannedAt: Date? {
        scannedAtMs.map { Date(timeIntervalSince1970: TimeInterval($0) / 1000) }
    }

    public var checkedAt: Date { Date(timeIntervalSince1970: TimeInterval(checkedAtMs) / 1000) }

    public var notWatched: Reason? { reasons.first { $0.code == Self.notWatchedCode } }

    public var problems: [Reason] { reasons.filter { $0.code != Self.notWatchedCode } }
}

public struct CleanupPlan: Codable, Hashable, Sendable {
    public var ruleVersion: String
    public var findings: [Finding]
    public var excludedCount: UInt64
    public var excludedByPath: UInt64
    public var excludedByClass: UInt64
    public var executableCount: UInt64
    public var potentiallyReclaimableBytes: Int64?
    public var statement: String
    public var preview: PreviewStatus
}

public struct CoverageGap: Codable, Hashable, Sendable {
    public var kind: String
    public var path: String?
    public var code: Int32?
    public var explanation: String
}

public struct CoverageNote: Codable, Hashable, Sendable {
    public var kind: String
    public var resolvedPath: String?
    public var explanation: String
}

public struct StorageTotals: Codable, Hashable, Sendable {
    public var namedLogicalBytes: Int64
    public var uniqueLogicalBytes: Int64
    public var uniqueAllocatedBytes: Int64
    public var regularNames: UInt64
    public var uniqueRegularFiles: UInt64
    public var directories: UInt64
    public var symlinks: UInt64
    public var otherEntries: UInt64
    public var allocationUnknown: UInt64
    public var uniquePrivateBytes: Int64
    public var privateSizeUnknown: UInt64
    public var mayShareBlockFiles: UInt64
    public var shareFlagUnknown: UInt64
}

public struct VolumeReading: Codable, Hashable, Sendable {
    public var availableBytes: UInt64?
    public var totalBytes: UInt64?
    public var fileSystem: String?
    public var failure: String?
}

public struct HostFacts: Codable, Hashable, Sendable {
    public var operatingSystemVersion: String
    public var architecture: String
    public var physicalMemoryBytes: UInt64?
    public var modelIdentifier: String?
}

public enum AgentFamily: String, Codable, Hashable, Sendable {
    case claudeCode
    case codex
    case copilotCli
}

public enum AgentLayout: String, Codable, Hashable, Sendable {
    case stateHome
    case projectConfiguration
    case scratchpad
}

public enum ActivityEvidence: String, Codable, Hashable, Sendable {
    case processNameObserved
    case unknown
    case visibilityUnavailable
}

public struct AgentCount: Codable, Hashable, Sendable {
    public var label: String
    public var value: UInt64
}

public struct AgentReport: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var family: AgentFamily
    public var layout: AgentLayout
    public var relativePath: String
    public var version: String?
    public var activity: ActivityEvidence
    public var counts: [AgentCount]
    public var limitations: [String]
    public var evidence: [Reason]

    public var displayPath: String { relativePath.isEmpty ? "(granted folder)" : relativePath }
}

public struct ScanSnapshot: Codable, Hashable, Sendable {
    public var rootPath: String
    public var scannedAtMs: Int64
    public var totals: StorageTotals
    public var findings: [Finding]
    public var agents: [AgentReport]
    public var gaps: [CoverageGap]
    public var notes: [CoverageNote]
    public var visitedEntries: UInt64
    public var peakDirectoryWorkers: UInt32
    public var ruleVersion: String
    public var volume: VolumeReading
    public var host: HostFacts

    public var isComplete: Bool { gaps.isEmpty }
    public var wasCancelled: Bool { gaps.contains { $0.kind == "cancelled" } }
}

public struct Grant: Codable, Hashable, Sendable, Identifiable {
    public var id: Int64
    public var path: String
    public var createdAtMs: Int64
}

public struct Exclusion: Codable, Hashable, Sendable, Identifiable {
    public var id: Int64
    public var grantId: Int64
    public var relativePath: String
}

public struct ClassExclusion: Codable, Hashable, Sendable, Identifiable {
    public var id: Int64
    public var grantId: Int64?
    public var kind: String

    public var findingKind: FindingKind? { FindingKind(rawValue: kind) }
    public var appliesToAllFolders: Bool { grantId == nil }
}

public struct ActivityEvent: Codable, Hashable, Sendable, Identifiable {
    public var id: Int64
    public var atMs: Int64
    public var kind: String
    public var rootPath: String
    public var summary: String

    public var date: Date { Date(timeIntervalSince1970: TimeInterval(atMs) / 1000) }
}

public struct SessionView: Codable, Hashable, Sendable {
    public var grants: [Grant]
    public var exclusions: [Exclusion]
    public var classExclusions: [ClassExclusion]
    public var activity: [ActivityEvent]
    public var canPersist: Bool
    public var blockingError: String?
    public var notice: String?
    public var scanningGrantId: Int64?
    public var scannedGrantIds: [Int64]
    public var previewRevision: UInt64

    public static let empty = SessionView(
        grants: [],
        exclusions: [],
        classExclusions: [],
        activity: [],
        canPersist: false,
        blockingError: nil,
        notice: nil,
        scanningGrantId: nil,
        scannedGrantIds: [],
        previewRevision: 0
    )
}

public struct ScanOutcome: Codable, Hashable, Sendable {
    public var accepted: Bool
    public var grantId: Int64
    public var snapshot: ScanSnapshot
}

public struct ScanTicket: Codable, Hashable, Sendable {
    public var grantId: Int64
    public var generation: UInt64
}

public struct ScanStarted: Codable, Hashable, Sendable {
    public var ticket: ScanTicket
    public var view: SessionView
}

public struct ScanResult: Codable, Hashable, Sendable {
    public var outcome: ScanOutcome
    public var view: SessionView
}

public struct GrantAdded: Codable, Hashable, Sendable {
    public var grantId: Int64
    public var view: SessionView
}

public struct BuildInfo: Codable, Hashable, Sendable {
    public var productVersion: String
    public var ruleVersion: String
    public var mutationEnabled: Bool
    public var storeSchemaVersion: Int64
    public var maximumCatalogEntries: UInt64
    public var maximumDirectoryWorkers: UInt64
    public var planStatement: String
}

public enum MutationStatus: String, Codable, Hashable, Sendable {
    case moved
    case restored
    case occupiedIdentical
    case skipped
    case refused

    public var title: String {
        switch self {
        case .moved: "Moved"
        case .restored: "Restored"
        case .occupiedIdentical: "Destination occupied"
        case .skipped: "Skipped"
        case .refused: "Refused"
        }
    }
}

public struct MutationOutcome: Codable, Hashable, Sendable {
    public var status: MutationStatus
    public var custodyItemId: Int64?
    public var findingId: String?
    public var detail: String

    public var summary: String { "\(status.title): \(detail)" }
}

public enum CustodyState: String, Codable, Hashable, Sendable {
    case planned
    case intentRecorded
    case custodyConfirmed
    case restored
    case occupiedIdentical
    case skipped
    case refused
    case unresolved

    public var title: String {
        switch self {
        case .planned: "Planned"
        case .intentRecorded: "Intent recorded"
        case .custodyConfirmed: "Held"
        case .restored: "Restored"
        case .occupiedIdentical: "Held (destination occupied)"
        case .skipped: "Skipped"
        case .refused: "Refused"
        case .unresolved: "Unresolved"
        }
    }

    public var isRestorable: Bool {
        self == .custodyConfirmed || self == .occupiedIdentical
    }
}

public struct CustodyRecord: Codable, Hashable, Sendable, Identifiable {
    public var id: Int64
    public var state: CustodyState
    public var sourceParent: String
    public var sourceName: String
    public var custodyParent: String
    public var custodyName: String
    public var fingerprint: FileFingerprint
    public var reason: String?
    public var updatedAtMs: Int64

    public var sourcePath: String {
        sourceParent.hasSuffix("/") ? sourceParent + sourceName : sourceParent + "/" + sourceName
    }

    public var custodyPath: String {
        custodyParent.hasSuffix("/") ? custodyParent + custodyName : custodyParent + "/" + custodyName
    }

    public var updatedAt: Date { Date(timeIntervalSince1970: TimeInterval(updatedAtMs) / 1000) }
}

public struct FileFingerprint: Codable, Hashable, Sendable {
    public var device: UInt64
    public var inode: UInt64
    public var size: UInt64
    public var modifiedAt: Int64
}

public enum CapabilityStatus: String, Codable, Hashable, Sendable {
    case available
    case unavailable
}

public struct Capability: Codable, Hashable, Sendable, Identifiable {
    public var name: String
    public var status: CapabilityStatus
    public var detail: String

    public var id: String { name }
}

struct ErrorBody: Codable, Sendable {
    var status: String
    var message: String
}
