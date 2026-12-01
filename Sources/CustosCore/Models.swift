import Foundation

public struct FileIdentity: Hashable, Sendable, Codable {
    public var device: UInt64
    public var inode: UInt64

    public init(device: UInt64, inode: UInt64) {
        self.device = device
        self.inode = inode
    }
}

public enum EntryKind: String, Sendable, Equatable, Codable {
    case regular
    case directory
    case symlink
    case other
}

public struct CatalogEntry: Sendable, Equatable {
    public var relativePath: String
    public var name: String
    public var identity: FileIdentity
    public var kind: EntryKind
    public var logicalBytes: Int64
    public var allocatedBytes: Int64?
    public var linkCount: Int
    public var depth: Int

    public init(
        relativePath: String,
        name: String,
        identity: FileIdentity,
        kind: EntryKind,
        logicalBytes: Int64,
        allocatedBytes: Int64?,
        linkCount: Int,
        depth: Int
    ) {
        self.relativePath = relativePath
        self.name = name
        self.identity = identity
        self.kind = kind
        self.logicalBytes = logicalBytes
        self.allocatedBytes = allocatedBytes
        self.linkCount = linkCount
        self.depth = depth
    }
}

public struct DirectoryJob: Sendable, Equatable {
    public var path: String
    public var relativePath: String
    public var depth: Int
    public var identity: FileIdentity

    public init(path: String, relativePath: String, depth: Int, identity: FileIdentity) {
        self.path = path
        self.relativePath = relativePath
        self.depth = depth
        self.identity = identity
    }
}

public struct StorageTotals: Sendable, Equatable {
    public private(set) var namedLogicalBytes: Int64 = 0
    public private(set) var uniqueLogicalBytes: Int64 = 0
    public private(set) var uniqueAllocatedBytes: Int64 = 0
    public private(set) var regularNames: Int = 0
    public private(set) var uniqueRegularFiles: Int = 0
    public private(set) var directories: Int = 0
    public private(set) var symlinks: Int = 0
    public private(set) var otherEntries: Int = 0
    public private(set) var allocationUnknown: Int = 0
    private var seenRegularFiles: Set<FileIdentity> = []

    public init() {}

    public mutating func include(_ entry: CatalogEntry) {
        switch entry.kind {
        case .regular:
            regularNames += 1
            namedLogicalBytes += entry.logicalBytes
            if seenRegularFiles.insert(entry.identity).inserted {
                uniqueRegularFiles += 1
                uniqueLogicalBytes += entry.logicalBytes
                if let allocated = entry.allocatedBytes {
                    uniqueAllocatedBytes += allocated
                } else {
                    allocationUnknown += 1
                }
            }
        case .directory:
            directories += 1
        case .symlink:
            symlinks += 1
        case .other:
            otherEntries += 1
        }
    }
}

public struct ScanBudget: Sendable, Equatable {
    public var maxEntries: Int
    public var maxDepth: Int
    public var maxDirectoryWorkers: Int

    public static let readOnlyDefault = ScanBudget(
        maxEntries: CustosContract.maximumCatalogEntries,
        maxDepth: 64,
        maxDirectoryWorkers: CustosContract.maximumDirectoryWorkers
    )

    public init(maxEntries: Int, maxDepth: Int, maxDirectoryWorkers: Int) {
        self.maxEntries = min(CustosContract.maximumCatalogEntries, max(1, maxEntries))
        self.maxDepth = min(CustosContract.maximumScanDepth, max(0, maxDepth))
        self.maxDirectoryWorkers = min(CustosContract.maximumDirectoryWorkers, max(1, maxDirectoryWorkers))
    }
}

public struct ScanProgress: Sendable, Equatable {
    public var visitedEntries: Int

    public init(visitedEntries: Int) {
        self.visitedEntries = visitedEntries
    }
}

public struct ScanHooks: Sendable {
    public var beforeList: @Sendable () -> Void
    public var afterList: @Sendable () -> Void

    public init(beforeList: @escaping @Sendable () -> Void, afterList: @escaping @Sendable () -> Void) {
        self.beforeList = beforeList
        self.afterList = afterList
    }

    public static let none = ScanHooks(beforeList: {}, afterList: {})
}

public enum PathScope {
    /// Whether `prefix` applies to `path`. An empty prefix applies to every non-empty path.
    /// A prefix never matches a longer name that merely shares its leading characters.
    public static func covers(path: String, prefix: String) -> Bool {
        if prefix == "." {
            return path.isEmpty
        }
        if prefix.isEmpty {
            return !path.isEmpty
        }
        return path == prefix || path.hasPrefix(prefix + "/")
    }
}
