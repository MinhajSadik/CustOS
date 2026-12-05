import CustosCoreFFI
import Foundation

public enum CustosError: Error, Equatable, Sendable {
    case abiMismatch(expected: UInt32, found: UInt32)
    case request(status: String, message: String)
    case missingResponse(status: UInt32)
    case undecodable(String)

    public var message: String {
        switch self {
        case .abiMismatch(let expected, let found):
            "The Custos core library has interface version \(found), but this app expects \(expected). Reinstall Custos."
        case .request(_, let message):
            message
        case .missingResponse(let status):
            "The Custos core returned no response (status \(status))."
        case .undecodable(let detail):
            "The Custos core returned a response this app could not read. \(detail)"
        }
    }
}

private final class ProgressRelay: Sendable {
    let handler: @Sendable (UInt64) -> Void

    init(_ handler: @escaping @Sendable (UInt64) -> Void) {
        self.handler = handler
    }
}

public final class CustosEngine: @unchecked Sendable {
    public static let expectedABIVersion = UInt32(CUSTOS_ABI_VERSION)

    private let handle: OpaquePointer
    public let initialView: SessionView

    public static var abiVersion: UInt32 { custos_abi_version() }

    public init(stateDirectory: URL?) throws {
        let found = custos_abi_version()
        guard found == Self.expectedABIVersion else {
            throw CustosError.abiMismatch(expected: Self.expectedABIVersion, found: found)
        }
        var session: OpaquePointer?
        var response: UnsafeMutablePointer<CChar>?
        let status: CustosStatus
        if let stateDirectory {
            let path = try Self.checkedText(stateDirectory.path, "settings folder")
            status = path.withCString { custos_session_open($0, &session, &response) }
        } else {
            status = custos_session_open(nil, &session, &response)
        }
        let data: Data
        do {
            data = try Self.consume(status: status, response: response)
        } catch {
            if let session { custos_session_free(session) }
            throw error
        }
        guard let session else { throw CustosError.missingResponse(status: status.rawValue) }
        do {
            initialView = try Self.decode(SessionView.self, data)
        } catch {
            custos_session_free(session)
            throw error
        }
        handle = session
    }

    deinit {
        custos_session_free(handle)
    }

    public static func buildInfo() throws -> BuildInfo {
        try decode(BuildInfo.self, takeString(custos_build_info_json()))
    }

    public static func capabilities() throws -> [Capability] {
        try decode([Capability].self, takeString(custos_capabilities_json()))
    }

    public static func hostFacts() throws -> HostFacts {
        try decode(HostFacts.self, takeString(custos_host_facts_json()))
    }

    public func view() throws -> SessionView {
        try request(SessionView.self) { custos_session_view(handle, $0) }
    }

    public func addGrant(path: String) throws -> GrantAdded {
        let path = try Self.checkedText(path, "folder path")
        return try request(GrantAdded.self) { out in
            path.withCString { custos_session_add_grant(handle, $0, out) }
        }
    }

    public func revokeGrant(id: Int64) throws -> SessionView {
        try request(SessionView.self) { custos_session_revoke_grant(handle, id, $0) }
    }

    public func addExclusion(grantID: Int64, relativePath: String) throws -> SessionView {
        let relativePath = try Self.checkedText(relativePath, "relative path")
        return try request(SessionView.self) { out in
            relativePath.withCString { custos_session_add_exclusion(handle, grantID, $0, out) }
        }
    }

    public func removeExclusion(id: Int64) throws -> SessionView {
        try request(SessionView.self) { custos_session_remove_exclusion(handle, id, $0) }
    }

    public func addClassExclusion(grantID: Int64, allFolders: Bool, kind: FindingKind) throws -> SessionView {
        try request(SessionView.self) { out in
            kind.rawValue.withCString { custos_session_add_class_exclusion(handle, grantID, allFolders, $0, out) }
        }
    }

    public func removeClassExclusion(id: Int64) throws -> SessionView {
        try request(SessionView.self) { custos_session_remove_class_exclusion(handle, id, $0) }
    }

    public func clearActivity() throws -> SessionView {
        try request(SessionView.self) { custos_session_clear_activity(handle, $0) }
    }

    public func cancelScan() throws -> SessionView {
        try request(SessionView.self) { custos_session_cancel_scan(handle, $0) }
    }

    public func snapshot(grantID: Int64) throws -> ScanSnapshot? {
        try request(ScanSnapshot?.self) { custos_session_snapshot(handle, grantID, $0) }
    }

    public func plan(grantID: Int64) throws -> CleanupPlan {
        try request(CleanupPlan.self) { custos_session_plan(handle, grantID, $0) }
    }

    public func moveFinding(grantID: Int64, findingID: String) throws -> MutationOutcome {
        let findingID = try Self.checkedText(findingID, "finding id")
        return try request(MutationOutcome.self) { out in
            findingID.withCString { custos_session_move(handle, grantID, $0, out) }
        }
    }

    public func restoreCustody(itemID: Int64) throws -> MutationOutcome {
        try request(MutationOutcome.self) { custos_session_restore(handle, itemID, $0) }
    }

    public func listCustody() throws -> [CustodyRecord] {
        try request([CustodyRecord].self) { custos_session_list_custody(handle, $0) }
    }

    public func beginScan(grantID: Int64) throws -> ScanStarted {
        try request(ScanStarted.self) { custos_session_begin_scan(handle, grantID, $0) }
    }

    public func runScan(_ ticket: ScanTicket, progress: @escaping @Sendable (UInt64) -> Void) throws -> ScanResult {
        let relay = ProgressRelay(progress)
        let context = Unmanaged.passUnretained(relay).toOpaque()
        return try withExtendedLifetime(relay) {
            try request(ScanResult.self) { out in
                custos_session_run_scan(
                    handle,
                    ticket.grantId,
                    ticket.generation,
                    { context, visited in
                        guard let context else { return }
                        Unmanaged<ProgressRelay>.fromOpaque(context).takeUnretainedValue().handler(visited)
                    },
                    context,
                    out
                )
            }
        }
    }

    public func scan(grantID: Int64, progress: @escaping @Sendable (UInt64) -> Void) throws -> ScanResult {
        try runScan(beginScan(grantID: grantID).ticket, progress: progress)
    }

    private func request<T: Decodable>(
        _ type: T.Type,
        _ call: (UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>) -> CustosStatus
    ) throws -> T {
        var response: UnsafeMutablePointer<CChar>?
        let status = call(&response)
        return try Self.decode(type, Self.consume(status: status, response: response))
    }

    private static func checkedText(_ text: String, _ what: String) throws -> String {
        guard !text.utf8.contains(0) else {
            throw CustosError.request(status: "invalidArgument", message: "The \(what) contains a NUL character.")
        }
        return text
    }

    private static func takeString(_ pointer: UnsafeMutablePointer<CChar>?) throws -> Data {
        guard let pointer else { throw CustosError.missingResponse(status: CUSTOS_STATUS_INTERNAL.rawValue) }
        defer { custos_string_free(pointer) }
        return Data(bytes: pointer, count: strlen(pointer))
    }

    private static func consume(status: CustosStatus, response: UnsafeMutablePointer<CChar>?) throws -> Data {
        guard let response else { throw CustosError.missingResponse(status: status.rawValue) }
        let data: Data
        do {
            defer { custos_string_free(response) }
            data = Data(bytes: response, count: strlen(response))
        }
        guard status == CUSTOS_STATUS_OK else {
            let body = try? JSONDecoder().decode(ErrorBody.self, from: data)
            throw CustosError.request(
                status: body?.status ?? "status \(status.rawValue)",
                message: body?.message ?? "The request failed."
            )
        }
        return data
    }

    private static func decode<T: Decodable>(_ type: T.Type, _ data: Data) throws -> T {
        do {
            return try JSONDecoder().decode(type, from: data)
        } catch {
            throw CustosError.undecodable(String(describing: error))
        }
    }
}
