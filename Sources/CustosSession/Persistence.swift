import CustosCore
import Darwin
import Foundation

public struct Grant: Codable, Sendable, Identifiable, Equatable {
    public var id: UUID
    public var path: String
    public var createdAt: Date

    public init(id: UUID, path: String, createdAt: Date) {
        self.id = id
        self.path = path
        self.createdAt = createdAt
    }
}

public struct Exclusion: Codable, Sendable, Identifiable, Equatable {
    public var id: UUID
    public var grantID: UUID
    public var relativePath: String

    public init(id: UUID, grantID: UUID, relativePath: String) {
        self.id = id
        self.grantID = grantID
        self.relativePath = relativePath
    }
}

public struct ActivityEvent: Codable, Sendable, Identifiable, Equatable {
    public var id: UUID
    public var at: Date
    public var kind: String
    public var rootPath: String
    public var summary: String

    public init(id: UUID, at: Date, kind: String, rootPath: String, summary: String) {
        self.id = id
        self.at = at
        self.kind = kind
        self.rootPath = rootPath
        self.summary = summary
    }
}

public struct PersistedState: Codable, Sendable, Equatable {
    public var schemaVersion: Int
    public var grants: [Grant]
    public var exclusions: [Exclusion]
    public var activity: [ActivityEvent]

    public init(schemaVersion: Int, grants: [Grant], exclusions: [Exclusion], activity: [ActivityEvent]) {
        self.schemaVersion = schemaVersion
        self.grants = grants
        self.exclusions = exclusions
        self.activity = activity
    }

    public static let empty = PersistedState(
        schemaVersion: CustosContract.stateSchemaVersion,
        grants: [],
        exclusions: [],
        activity: []
    )
}

public enum ActivityLog {
    public static let capacity = 100

    public static func appended(_ events: [ActivityEvent], _ event: ActivityEvent) -> [ActivityEvent] {
        var next = events
        next.append(event)
        if next.count > capacity {
            next.removeFirst(next.count - capacity)
        }
        return next
    }
}

public enum StoreLoadResult: Sendable, Equatable {
    case missing
    case ready(PersistedState)
    case unreadable(String)
    case unsupportedSchema(Int)
}

public enum StoreError: Error, Equatable {
    case refusingToOverwriteUnsupportedSchema
    case refusingToOverwriteUnreadable
    case stateLocationIsSymlink
    case stateLocationIsNotDirectory
}

public struct GrantStore: Sendable {
    public let directory: URL
    public var fileURL: URL { directory.appendingPathComponent("state.json", isDirectory: false) }

    public init(directory: URL) {
        self.directory = directory
    }

    public static func live() throws -> GrantStore {
        let base = try FileManager.default.url(
            for: .applicationSupportDirectory,
            in: .userDomainMask,
            appropriateFor: nil,
            create: true
        )
        return GrantStore(directory: base.appendingPathComponent("Custos", isDirectory: true))
    }

    public func load() -> StoreLoadResult {
        let path = fileURL.path
        guard FileManager.default.fileExists(atPath: path) else { return .missing }
        if isSymlink(path) {
            return .unreadable("Settings file is a symbolic link. Custos will not follow it.")
        }
        guard let data = try? Data(contentsOf: fileURL) else {
            return .unreadable("Settings file could not be read.")
        }
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        if let header = try? decoder.decode(SchemaHeader.self, from: data),
           header.schemaVersion != CustosContract.stateSchemaVersion {
            return .unsupportedSchema(header.schemaVersion)
        }
        do {
            return .ready(try decoder.decode(PersistedState.self, from: data))
        } catch {
            return .unreadable("Settings file could not be read.")
        }
    }

    public func save(_ state: PersistedState) throws {
        switch load() {
        case .unsupportedSchema:
            throw StoreError.refusingToOverwriteUnsupportedSchema
        case .unreadable:
            throw StoreError.refusingToOverwriteUnreadable
        case .missing, .ready:
            break
        }
        try prepareDirectory()
        if isSymlink(fileURL.path) {
            throw StoreError.stateLocationIsSymlink
        }
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        var payload = state
        payload.schemaVersion = CustosContract.stateSchemaVersion
        let data = try encoder.encode(payload)
        try data.write(to: fileURL, options: .atomic)
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: fileURL.path)
        try FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: directory.path)
    }

    private func prepareDirectory() throws {
        let path = directory.path
        if FileManager.default.fileExists(atPath: path) || isSymlink(path) {
            if isSymlink(path) { throw StoreError.stateLocationIsSymlink }
            var info = stat()
            guard lstat(path, &info) == 0, info.st_mode & S_IFMT == S_IFDIR else {
                throw StoreError.stateLocationIsNotDirectory
            }
        } else {
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        }
        try FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: path)
    }

    private func isSymlink(_ path: String) -> Bool {
        var info = stat()
        guard lstat(path, &info) == 0 else { return false }
        return info.st_mode & S_IFMT == S_IFLNK
    }
}

private struct SchemaHeader: Codable {
    var schemaVersion: Int
}
