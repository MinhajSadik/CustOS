import Foundation

public struct Reason: Sendable, Equatable, Hashable {
    public var code: String
    public var detail: String

    public init(code: String, detail: String) {
        self.code = code
        self.detail = detail
    }
}

public enum LifecycleState: String, Sendable, Equatable, Codable {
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

public enum FindingKind: String, Sendable, Equatable, Codable {
    case sourceControlDirectory
    case packageOrBuildDirectory
    case credentialFile
    case databaseFile
    case claudeDirectory
    case codexDirectory
    case claudeScratchpad

    public var isClaude: Bool {
        self == .claudeDirectory || self == .claudeScratchpad
    }

    public var isCodex: Bool {
        self == .codexDirectory
    }

    public var isProtectedOwner: Bool {
        switch self {
        case .sourceControlDirectory, .credentialFile, .databaseFile, .claudeDirectory, .codexDirectory, .claudeScratchpad:
            true
        case .packageOrBuildDirectory:
            false
        }
    }
}

public enum PlannedAction: Sendable, Equatable {
    case unavailable(Reason)

    public var isExecutable: Bool {
        switch self {
        case .unavailable:
            false
        }
    }

    public var explanation: String {
        switch self {
        case .unavailable(let reason):
            reason.detail
        }
    }
}

public struct Finding: Identifiable, Sendable, Equatable {
    public var id: String
    public var relativePath: String
    public var kind: FindingKind
    public var state: LifecycleState
    public var reasons: [Reason]
    public var itemCount: Int
    public var namedLogicalBytes: Int64
    public var namedAllocatedBytes: Int64
    public var allocationComplete: Bool
    public var sharedLink: Bool
    public var action: PlannedAction
    public var identity: FileIdentity
    public var ruleVersion: String

    public init(
        id: String,
        relativePath: String,
        kind: FindingKind,
        state: LifecycleState,
        reasons: [Reason],
        itemCount: Int,
        namedLogicalBytes: Int64,
        namedAllocatedBytes: Int64,
        allocationComplete: Bool,
        sharedLink: Bool,
        action: PlannedAction,
        identity: FileIdentity,
        ruleVersion: String
    ) {
        self.id = id
        self.relativePath = relativePath
        self.kind = kind
        self.state = state
        self.reasons = reasons
        self.itemCount = itemCount
        self.namedLogicalBytes = namedLogicalBytes
        self.namedAllocatedBytes = namedAllocatedBytes
        self.allocationComplete = allocationComplete
        self.sharedLink = sharedLink
        self.action = action
        self.identity = identity
        self.ruleVersion = ruleVersion
    }

    public var displayPath: String {
        relativePath.isEmpty ? "(granted folder)" : relativePath
    }
}

public struct CleanupPlan: Sendable, Equatable {
    public var ruleVersion: String
    public var findings: [Finding]
    public var excludedCount: Int
    public var executableCount: Int
    public var potentiallyReclaimableBytes: Int64?
    public var statement: String

    public init(
        ruleVersion: String,
        findings: [Finding],
        excludedCount: Int,
        executableCount: Int,
        potentiallyReclaimableBytes: Int64?,
        statement: String
    ) {
        self.ruleVersion = ruleVersion
        self.findings = findings
        self.excludedCount = excludedCount
        self.executableCount = executableCount
        self.potentiallyReclaimableBytes = potentiallyReclaimableBytes
        self.statement = statement
    }
}

public enum AgentFamily: String, Sendable, Equatable, Codable {
    case claudeCode
    case codex
}

public enum AgentLayout: String, Sendable, Equatable, Codable {
    case stateHome
    case projectConfiguration
    case scratchpad
}

public enum ActivityEvidence: String, Sendable, Equatable, Codable {
    case processNameObserved
    case unknown
    case visibilityUnavailable
}

public struct AgentCount: Sendable, Equatable {
    public var label: String
    public var value: Int

    public init(label: String, value: Int) {
        self.label = label
        self.value = value
    }
}

public struct AgentReport: Identifiable, Sendable, Equatable {
    public var id: String
    public var family: AgentFamily
    public var layout: AgentLayout
    public var relativePath: String
    public var version: String?
    public var activity: ActivityEvidence
    public var counts: [AgentCount]
    public var limitations: [String]
    public var evidence: [Reason]

    public init(
        id: String,
        family: AgentFamily,
        layout: AgentLayout,
        relativePath: String,
        version: String?,
        activity: ActivityEvidence,
        counts: [AgentCount],
        limitations: [String],
        evidence: [Reason]
    ) {
        self.id = id
        self.family = family
        self.layout = layout
        self.relativePath = relativePath
        self.version = version
        self.activity = activity
        self.counts = counts
        self.limitations = limitations
        self.evidence = evidence
    }

    public var displayPath: String {
        relativePath.isEmpty ? "(granted folder)" : relativePath
    }
}
