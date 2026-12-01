import Foundation

public enum CoverageGap: Sendable, Equatable, Hashable {
    case accessDenied(path: String)
    case rootUnavailable(code: Int32)
    case notDirectory
    case unreadableName(parentPath: String)
    case volumeBoundary(path: String)
    case descentRefused(path: String)
    case identityChanged(path: String)
    case entryBudget
    case depthBudget
    case cancelled
    case listingFailed(path: String, code: Int32)

    public var explanation: String {
        switch self {
        case .accessDenied(let path):
            return "Access was denied while reading \(Self.display(path)). Entries below it were not scanned."
        case .rootUnavailable(let code):
            return "The granted folder could not be opened (system code \(code))."
        case .notDirectory:
            return "The granted path is not a directory."
        case .unreadableName(let parentPath):
            return "A name inside \(Self.display(parentPath)) was not valid text. That entry was skipped."
        case .volumeBoundary(let path):
            return "\(Self.display(path)) is on another volume. Custos did not cross into it."
        case .descentRefused(let path):
            return "Custos refused to follow \(Self.display(path)). It did not look like the directory that was listed."
        case .identityChanged(let path):
            return "\(Self.display(path)) changed identity before it could be listed. Its contents were not scanned."
        case .entryBudget:
            return "The scan stopped because it reached the entry limit. The result is partial."
        case .depthBudget:
            return "The scan did not descend past the depth limit. The result is partial."
        case .cancelled:
            return "The scan was cancelled. Entries not yet visited are absent."
        case .listingFailed(let path, let code):
            return "Listing \(Self.display(path)) failed (system code \(code))."
        }
    }

    private static func display(_ path: String) -> String {
        path.isEmpty ? "the granted folder" : path
    }
}

public enum CoverageNote: Sendable, Equatable, Hashable {
    case rootSymlinkFollowed(resolvedPath: String)

    public var explanation: String {
        switch self {
        case .rootSymlinkFollowed(let resolvedPath):
            return "The granted path is a symbolic link. This scan listed \(resolvedPath) and did not follow links inside it."
        }
    }
}

public struct VolumeReading: Sendable, Equatable {
    public var availableBytes: UInt64?
    public var totalBytes: UInt64?
    public var fileSystem: String?
    public var failure: String?

    public init(availableBytes: UInt64?, totalBytes: UInt64?, fileSystem: String?, failure: String?) {
        self.availableBytes = availableBytes
        self.totalBytes = totalBytes
        self.fileSystem = fileSystem
        self.failure = failure
    }
}

public struct HostFacts: Sendable, Equatable {
    public var operatingSystemVersion: String
    public var architecture: String
    public var physicalMemoryBytes: UInt64?
    public var modelIdentifier: String?

    public init(
        operatingSystemVersion: String,
        architecture: String,
        physicalMemoryBytes: UInt64?,
        modelIdentifier: String?
    ) {
        self.operatingSystemVersion = operatingSystemVersion
        self.architecture = architecture
        self.physicalMemoryBytes = physicalMemoryBytes
        self.modelIdentifier = modelIdentifier
    }
}

public struct ProcessObservation: Sendable, Equatable {
    public var claudeNameObserved: Bool
    public var codexNameObserved: Bool
    public var failed: Bool

    public init(claudeNameObserved: Bool, codexNameObserved: Bool, failed: Bool) {
        self.claudeNameObserved = claudeNameObserved
        self.codexNameObserved = codexNameObserved
        self.failed = failed
    }
}
