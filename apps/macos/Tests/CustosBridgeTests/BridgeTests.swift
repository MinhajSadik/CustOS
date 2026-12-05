import CustosBridge
import Darwin
import Foundation
import Synchronization
import XCTest

final class BridgeTests: XCTestCase {
    private var cleanup: [URL] = []

    override class func setUp() {
        super.setUp()
        setenv("CUSTOS_TEST_ISOLATION", "1", 1)
    }

    override func tearDown() {
        for url in cleanup {
            try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: url.path)
            try? FileManager.default.removeItem(at: url)
        }
        cleanup.removeAll()
        super.tearDown()
    }

    private func makeTemp() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("custos-bridge-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        cleanup.append(url)
        return url
    }

    private func write(_ contents: String, _ url: URL) throws {
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data(contents.utf8).write(to: url)
    }

    func testInterfaceVersionAndBuildInfo() throws {
        XCTAssertEqual(CustosEngine.abiVersion, CustosEngine.expectedABIVersion)
        let build = try CustosEngine.buildInfo()
        XCTAssertTrue(build.mutationEnabled)
        XCTAssertEqual(build.ruleVersion, "custos.rules.v7")
        XCTAssertEqual(build.maximumDirectoryWorkers, 2)
        XCTAssertTrue(build.planStatement.contains("Purge is not available"))
        let host = try CustosEngine.hostFacts()
        XCTAssertFalse(host.operatingSystemVersion.isEmpty)
        let capabilities = try CustosEngine.capabilities()
        XCTAssertEqual(capabilities.first { $0.name == "Symbolic-link containment" }?.status, .available)
        XCTAssertEqual(capabilities.first { $0.name == "Cleanup actions" }?.status, .available)
        XCTAssertEqual(capabilities.first { $0.name == "Process names" }?.status, .available)
    }

    func testFullFlowThroughTheRustCore() throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        try write("CANARY_SWIFT_BRIDGE", tree.appendingPathComponent("node_modules/pkg/index.js"))
        try write("keep", tree.appendingPathComponent(".env"))
        try write("ref", tree.appendingPathComponent(".git/HEAD"))
        for index in 0..<700 {
            try write("", tree.appendingPathComponent("files/f\(index)"))
        }
        let engine = try CustosEngine(stateDirectory: state)
        XCTAssertTrue(engine.initialView.canPersist)
        XCTAssertNil(engine.initialView.blockingError)
        let added = try engine.addGrant(path: tree.path + "/")
        XCTAssertEqual(added.view.grants.map(\.path), [tree.path])
        let seen = Mutex<[UInt64]>([])
        let result = try engine.scan(grantID: added.grantId) { visited in
            seen.withLock { $0.append(visited) }
        }
        XCTAssertTrue(result.outcome.accepted)
        XCTAssertTrue(result.outcome.snapshot.isComplete)
        XCTAssertEqual(seen.withLock { $0.last }, result.outcome.snapshot.visitedEntries)
        XCTAssertEqual(result.view.scannedGrantIds, [added.grantId])
        XCTAssertEqual(result.view.activity.first?.kind, "scanFinished")
        let encoded = String(decoding: try JSONEncoder().encode(result), as: UTF8.self)
        XCTAssertFalse(encoded.contains("CANARY_SWIFT_BRIDGE"))

        var plan = try engine.plan(grantID: added.grantId)
        XCTAssertEqual(plan.executableCount, 0)
        XCTAssertNil(plan.potentiallyReclaimableBytes)
        XCTAssertTrue(plan.findings.allSatisfy { $0.action.kind == "unavailable" })
        XCTAssertTrue(plan.findings.contains { $0.relativePath == "node_modules" && $0.state == .reviewRequired })
        XCTAssertTrue(plan.findings.contains { $0.relativePath == ".env" && $0.kind == .credentialFile })

        let excluded = try engine.addExclusion(grantID: added.grantId, relativePath: "node_modules")
        plan = try engine.plan(grantID: added.grantId)
        XCTAssertEqual(plan.excludedCount, 1)
        XCTAssertFalse(plan.findings.contains { $0.relativePath == "node_modules" })
        _ = try engine.removeExclusion(id: try XCTUnwrap(excluded.exclusions.first).id)
        XCTAssertNotNil(try engine.snapshot(grantID: added.grantId))

        XCTAssertEqual(plan.preview.validity, .current)
        XCTAssertEqual(plan.preview.coverage, .complete)
        XCTAssertFalse(plan.preview.executionEligible)
        XCTAssertEqual(plan.preview.executionReason.code, "execution.revalidation-required")
        let scoped = try engine.addClassExclusion(grantID: added.grantId, allFolders: false, kind: .credentialFile)
        XCTAssertEqual(scoped.classExclusions.map(\.grantId), [added.grantId])
        let global = try engine.addClassExclusion(grantID: added.grantId, allFolders: true, kind: .packageOrBuildDirectory)
        XCTAssertEqual(global.classExclusions.last?.appliesToAllFolders, true)
        XCTAssertGreaterThan(global.previewRevision, scoped.previewRevision)
        let classPlan = try engine.plan(grantID: added.grantId)
        XCTAssertEqual(classPlan.excludedByClass, 2)
        XCTAssertEqual(classPlan.preview.snapshotId, plan.preview.snapshotId)
        XCTAssertFalse(classPlan.findings.contains { $0.kind == .credentialFile || $0.kind == .packageOrBuildDirectory })
        let scopedID = try XCTUnwrap(scoped.classExclusions.first).id
        _ = try engine.removeClassExclusion(id: scopedID)
        XCTAssertThrowsError(try engine.removeClassExclusion(id: scopedID)) { error in
            guard case CustosError.request(let status, _) = error else { return XCTFail("\(error)") }
            XCTAssertEqual(status, "notFound")
        }
        XCTAssertTrue(try engine.plan(grantID: added.grantId).findings.contains { $0.kind == .credentialFile })

        let revoked = try engine.revokeGrant(id: added.grantId)
        XCTAssertTrue(revoked.grants.isEmpty)
        XCTAssertNil(try engine.snapshot(grantID: added.grantId))
        XCTAssertTrue(try engine.clearActivity().activity.isEmpty)
    }

    func testErrorsArriveAsTypedFailures() throws {
        let engine = try CustosEngine(stateDirectory: try makeTemp())
        XCTAssertThrowsError(try engine.addGrant(path: "relative/path")) { error in
            guard case .request(let status, _) = error as? CustosError else { return XCTFail("unexpected \(error)") }
            XCTAssertEqual(status, "invalidArgument")
        }
        XCTAssertThrowsError(try engine.revokeGrant(id: 424_242)) { error in
            guard case .request(let status, _) = error as? CustosError else { return XCTFail("unexpected \(error)") }
            XCTAssertEqual(status, "notFound")
        }
        let temp = try makeTemp()
        XCTAssertThrowsError(try engine.addGrant(path: temp.path + "/inner\u{0}/../..")) { error in
            guard case .request(let status, let message) = error as? CustosError else { return XCTFail("unexpected \(error)") }
            XCTAssertEqual(status, "invalidArgument")
            XCTAssertTrue(message.contains("NUL"))
        }
        XCTAssertTrue(try engine.view().grants.isEmpty)
        XCTAssertThrowsError(try engine.addExclusion(grantID: 1, relativePath: "a\u{0}b"))
    }

    func testCancellationFromAnotherThreadDiscardsTheResult() throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        for directory in 0..<40 {
            let folder = tree.appendingPathComponent("d\(directory)", isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            for file in 0..<500 {
                FileManager.default.createFile(atPath: folder.appendingPathComponent("f\(file)").path, contents: nil)
            }
        }
        let engine = try CustosEngine(stateDirectory: state)
        let grant = try engine.addGrant(path: tree.path).grantId
        let started = DispatchSemaphore(value: 0)
        let signalled = Atomic<Bool>(false)
        let finished = expectation(description: "scan finished")
        let outcome = Mutex<ScanResult?>(nil)
        DispatchQueue.global().async {
            let result = try? engine.scan(grantID: grant) { _ in
                if !signalled.exchange(true, ordering: .relaxed) { started.signal() }
            }
            outcome.withLock { $0 = result }
            finished.fulfill()
        }
        XCTAssertEqual(started.wait(timeout: .now() + 10), .success)
        let cancelledAt = Date()
        let view = try engine.cancelScan()
        XCTAssertNil(view.scanningGrantId)
        wait(for: [finished], timeout: 10)
        let elapsed = Date().timeIntervalSince(cancelledAt)
        let result = try XCTUnwrap(outcome.withLock { $0 })
        XCTAssertFalse(result.outcome.accepted)
        XCTAssertTrue(result.outcome.snapshot.wasCancelled)
        XCTAssertLessThan(result.outcome.snapshot.visitedEntries, 20_041)
        XCTAssertLessThan(elapsed, 0.5)
        XCTAssertEqual(try engine.view().activity.first?.summary, "Scan cancelled before a new result was kept.")
        XCTAssertNil(try engine.snapshot(grantID: grant))
    }

    func testInMemorySessionWhenNoSettingsFolderIsAvailable() throws {
        let engine = try CustosEngine(stateDirectory: nil)
        XCTAssertFalse(engine.initialView.canPersist)
        XCTAssertTrue(engine.initialView.blockingError?.contains("nothing will be saved") ?? false)
        let tree = try makeTemp()
        try write("x", tree.appendingPathComponent("a"))
        let grant = try engine.addGrant(path: tree.path).grantId
        XCTAssertTrue(try engine.scan(grantID: grant) { _ in }.outcome.accepted)
    }

    func testVersionOneSettingsWrittenBySwiftAreImportedAndLeftUnchanged() throws {
        struct LegacyGrant: Codable { var id: UUID; var path: String; var createdAt: Date }
        struct LegacyExclusion: Codable { var id: UUID; var grantID: UUID; var relativePath: String }
        struct LegacyEvent: Codable { var id: UUID; var at: Date; var kind: String; var rootPath: String; var summary: String }
        struct LegacyState: Codable { var schemaVersion: Int; var grants: [LegacyGrant]; var exclusions: [LegacyExclusion]; var activity: [LegacyEvent] }
        let directory = try makeTemp()
        let grantID = UUID()
        let created = Date(timeIntervalSince1970: 1_700_000_000)
        let legacy = LegacyState(
            schemaVersion: 1,
            grants: [LegacyGrant(id: grantID, path: "/tmp/example", createdAt: created)],
            exclusions: [LegacyExclusion(id: UUID(), grantID: grantID, relativePath: "node_modules")],
            activity: [LegacyEvent(id: UUID(), at: created, kind: "grantAdded", rootPath: "/tmp/example", summary: "Granted a folder for metadata scanning.")]
        )
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        let data = try encoder.encode(legacy)
        let file = directory.appendingPathComponent("state.json")
        try data.write(to: file)
        let engine = try CustosEngine(stateDirectory: directory)
        let view = engine.initialView
        XCTAssertEqual(view.grants.map(\.path), ["/tmp/example"])
        XCTAssertEqual(view.grants.first?.createdAtMs, 1_700_000_000_000)
        XCTAssertEqual(view.exclusions.map(\.relativePath), ["node_modules"])
        XCTAssertTrue(view.notice?.contains("imported 1 granted folders") ?? false)
        XCTAssertEqual(try Data(contentsOf: file), data)
        let attributes = try FileManager.default.attributesOfItem(atPath: directory.appendingPathComponent("custos.sqlite3").path)
        XCTAssertEqual((attributes[.posixPermissions] as? Int ?? 0) & 0o777, 0o600)
    }

    func testRepeatedOpenAndCloseReleasesSessions() throws {
        let directory = try makeTemp()
        for _ in 0..<50 {
            let engine = try CustosEngine(stateDirectory: directory)
            _ = try engine.view()
        }
        let engine = try CustosEngine(stateDirectory: directory)
        XCTAssertTrue(engine.initialView.canPersist)
    }

    private func touchMtime(_ url: URL, stamp: String) throws {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/touch")
        process.arguments = ["-t", stamp, url.path]
        try process.run()
        process.waitUntilExit()
        XCTAssertEqual(process.terminationStatus, 0)
    }

    private func writeGoCache(in tree: URL) throws -> URL {
        let cache = tree.appendingPathComponent("go-build", isDirectory: true)
        try FileManager.default.createDirectory(at: cache, withIntermediateDirectories: true)
        try write("Go build cache", cache.appendingPathComponent("README"))
        try write("0", cache.appendingPathComponent("trim.txt"))
        try write("", cache.appendingPathComponent("log.txt"))
        for index in 0...255 {
            let folder = cache.appendingPathComponent(String(format: "%02x", index), isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        }
        let name = String(repeating: "b", count: 64) + "-a"
        let entry = cache.appendingPathComponent("ab", isDirectory: true).appendingPathComponent(name)
        try write("old-cache-bytes", entry)
        try touchMtime(entry, stamp: "202001010000")
        return entry
    }

    func testGoTrimEntryMovesRestoresAndListsCustody() throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        let entry = try writeGoCache(in: tree)
        let engine = try CustosEngine(stateDirectory: state)
        let grant = try engine.addGrant(path: tree.path).grantId
        XCTAssertTrue(try engine.scan(grantID: grant) { _ in }.outcome.accepted)
        let plan = try engine.plan(grantID: grant)
        XCTAssertGreaterThanOrEqual(plan.executableCount, 1)
        XCTAssertFalse(plan.preview.executionEligible)
        let finding = try XCTUnwrap(plan.findings.first { $0.kind == .goBuildCacheEntry })
        XCTAssertTrue(finding.action.isExecutable)
        XCTAssertTrue(FileManager.default.fileExists(atPath: entry.path))

        let moved = try engine.moveFinding(grantID: grant, findingID: finding.id)
        XCTAssertEqual(moved.status, .moved)
        let itemID = try XCTUnwrap(moved.custodyItemId)
        XCTAssertFalse(FileManager.default.fileExists(atPath: entry.path))

        let listed = try engine.listCustody()
        XCTAssertEqual(listed.count, 1)
        XCTAssertEqual(listed[0].id, itemID)
        XCTAssertEqual(listed[0].state, .custodyConfirmed)
        XCTAssertTrue(listed[0].state.isRestorable)
        XCTAssertTrue(FileManager.default.fileExists(atPath: listed[0].custodyPath))

        let restored = try engine.restoreCustody(itemID: itemID)
        XCTAssertEqual(restored.status, .restored)
        XCTAssertTrue(FileManager.default.fileExists(atPath: entry.path))
        XCTAssertEqual(try String(contentsOf: entry, encoding: .utf8), "old-cache-bytes")
        XCTAssertEqual(try engine.listCustody().first?.state, .restored)
    }

    func testReplacedGoEntryIsSkippedBeforeRename() throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        let entry = try writeGoCache(in: tree)
        let engine = try CustosEngine(stateDirectory: state)
        let grant = try engine.addGrant(path: tree.path).grantId
        XCTAssertTrue(try engine.scan(grantID: grant) { _ in }.outcome.accepted)
        let finding = try XCTUnwrap(try engine.plan(grantID: grant).findings.first { $0.kind == .goBuildCacheEntry })
        try FileManager.default.removeItem(at: entry)
        try write("replaced-after-scan", entry)
        let outcome = try engine.moveFinding(grantID: grant, findingID: finding.id)
        XCTAssertEqual(outcome.status, .skipped)
        XCTAssertEqual(try String(contentsOf: entry, encoding: .utf8), "replaced-after-scan")
    }

    func testRestoreReportsOccupiedIdenticalDestination() throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        let entry = try writeGoCache(in: tree)
        let engine = try CustosEngine(stateDirectory: state)
        let grant = try engine.addGrant(path: tree.path).grantId
        XCTAssertTrue(try engine.scan(grantID: grant) { _ in }.outcome.accepted)
        let finding = try XCTUnwrap(try engine.plan(grantID: grant).findings.first { $0.kind == .goBuildCacheEntry })
        let moved = try engine.moveFinding(grantID: grant, findingID: finding.id)
        let itemID = try XCTUnwrap(moved.custodyItemId)
        try write("old-cache-bytes", entry)
        try touchMtime(entry, stamp: "202001010000")
        let occupied = try engine.restoreCustody(itemID: itemID)
        XCTAssertEqual(occupied.status, .occupiedIdentical)
        XCTAssertEqual(occupied.detail, "The destination name is occupied by identical content. Custody was kept.")
        XCTAssertEqual(try engine.listCustody().first?.state, .occupiedIdentical)
        XCTAssertTrue(FileManager.default.fileExists(atPath: try XCTUnwrap(engine.listCustody().first).custodyPath))
    }
}
