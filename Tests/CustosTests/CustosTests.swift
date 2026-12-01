import CustosCleanup
import CustosCore
import CustosPlatformMac
import CustosSession
import Darwin
import Foundation
import Synchronization
import XCTest

final class CustosTests: XCTestCase {
    func testPathScopeDoesNotConfusePrefixes() {
        XCTAssertTrue(PathScope.covers(path: "node_modules/leftpad", prefix: "node_modules"))
        XCTAssertTrue(PathScope.covers(path: "node_modules", prefix: "node_modules"))
        XCTAssertFalse(PathScope.covers(path: "node_modules_backup", prefix: "node_modules"))
        XCTAssertTrue(PathScope.covers(path: "src/main.swift", prefix: ""))
        XCTAssertFalse(PathScope.covers(path: "", prefix: ""))
        XCTAssertTrue(PathScope.covers(path: "", prefix: "."))
        XCTAssertFalse(PathScope.covers(path: "src", prefix: "."))
    }

    func testBudgetClampsWorkersAndEntries() {
        let budget = ScanBudget(maxEntries: 5_000_000, maxDepth: 10_000, maxDirectoryWorkers: 8)
        XCTAssertEqual(budget.maxEntries, CustosContract.maximumCatalogEntries)
        XCTAssertEqual(budget.maxDirectoryWorkers, 2)
        XCTAssertEqual(budget.maxDepth, CustosContract.maximumScanDepth)
        XCTAssertFalse(CustosContract.mutationEnabled)
    }

    func testUniqueBytesIgnoreExtraHardLinkNames() {
        var totals = StorageTotals()
        let identity = FileIdentity(device: 1, inode: 9)
        totals.include(regular(path: "a", identity: identity, logical: 100, allocated: 80))
        totals.include(regular(path: "b", identity: identity, logical: 100, allocated: 80))
        totals.include(regular(path: "c", identity: FileIdentity(device: 1, inode: 10), logical: 5, allocated: nil))
        XCTAssertEqual(totals.namedLogicalBytes, 205)
        XCTAssertEqual(totals.uniqueLogicalBytes, 105)
        XCTAssertEqual(totals.uniqueAllocatedBytes, 80)
        XCTAssertEqual(totals.uniqueRegularFiles, 2)
        XCTAssertEqual(totals.allocationUnknown, 1)
    }

    func testScratchpadShapeRequiresDocumentedAncestors() {
        XCTAssertTrue(
            ScratchpadRule.matches(
                relativePath: "claude-501/project/session/scratchpad",
                rootPath: "/private/tmp",
                name: "scratchpad",
                isDirectory: true
            )
        )
        XCTAssertFalse(
            ScratchpadRule.matches(
                relativePath: "scratchpad",
                rootPath: "/private/tmp",
                name: "scratchpad",
                isDirectory: true
            )
        )
        XCTAssertFalse(
            ScratchpadRule.matches(
                relativePath: "claude-501/scratchpad",
                rootPath: "/private/tmp",
                name: "scratchpad",
                isDirectory: true
            )
        )
        XCTAssertFalse(
            ScratchpadRule.matches(
                relativePath: "claude-501/project/session/scratchpad",
                rootPath: "/private/tmp",
                name: "scratchpad",
                isDirectory: false
            )
        )
    }

    func testPlanNeverEnablesMutationAndHonorsExclusions() {
        let disposable = finding(path: "temp/out", kind: .packageOrBuildDirectory, state: .verifiedDisposable)
        let cache = finding(path: "node_modules", kind: .packageOrBuildDirectory, state: .reviewRequired)
        let secret = finding(path: "node_modules/.env", kind: .credentialFile, state: .retained)
        let kept = finding(path: ".env", kind: .credentialFile, state: .retained)
        let plan = CleanupPlanFactory.make(
            findings: [disposable, cache, secret, kept],
            excludedPaths: ["node_modules"]
        )
        XCTAssertEqual(plan.executableCount, 0)
        XCTAssertNil(plan.potentiallyReclaimableBytes)
        XCTAssertEqual(plan.excludedCount, 2)
        XCTAssertEqual(plan.findings.map(\.relativePath), [".env", "temp/out"])
        XCTAssertEqual(plan.findings.first { $0.relativePath == "temp/out" }?.state, .reviewRequired)
        XCTAssertTrue(plan.findings.allSatisfy { !$0.action.isExecutable })
        XCTAssertTrue(plan.statement.contains("does not change files"))
    }

    func testScanAccountsForLinksSparseFilesAndRefusesSymlinkDescent() async throws {
        let root = try makeTemp()
        defer { remove(root) }
        let outside = try makeTemp()
        defer { remove(outside) }
        try Data("outside-secret".utf8).write(to: outside.appendingPathComponent("secret"))
        let dense = root.appendingPathComponent("dense")
        try Data(repeating: 0x61, count: 16_384).write(to: dense)
        try link(dense.path, root.appendingPathComponent("alias").path)
        let sparse = root.appendingPathComponent("sparse")
        let descriptor = Darwin.open(sparse.path, O_CREAT | O_WRONLY | O_EXCL, 0o600)
        XCTAssertGreaterThanOrEqual(descriptor, 0)
        XCTAssertEqual(Darwin.ftruncate(descriptor, 8 * 1024 * 1024), 0)
        Darwin.close(descriptor)
        XCTAssertEqual(symlink(outside.path, root.appendingPathComponent("linked-dir").path), 0)
        let canary = root.appendingPathComponent("notes.txt")
        try Data("CANARY_FILE_BODY_9f3a".utf8).write(to: canary)
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: canary.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: canary.path) }

        let snapshot = await SessionScanner().scan(rootPath: root.path)
        let canaryBytes = Int64("CANARY_FILE_BODY_9f3a".utf8.count)
        let named = Int64(16_384 + 16_384 + 8 * 1024 * 1024) + canaryBytes
        let unique = Int64(16_384 + 8 * 1024 * 1024) + canaryBytes
        XCTAssertTrue(snapshot.isComplete)
        XCTAssertEqual(snapshot.totals.regularNames, 4)
        XCTAssertEqual(snapshot.totals.uniqueRegularFiles, 3)
        XCTAssertEqual(snapshot.totals.symlinks, 1)
        XCTAssertEqual(snapshot.totals.namedLogicalBytes, named)
        XCTAssertEqual(snapshot.totals.uniqueLogicalBytes, unique)
        XCTAssertLessThan(snapshot.totals.uniqueAllocatedBytes, snapshot.totals.uniqueLogicalBytes)
        XCTAssertFalse(snapshot.textualSummary().contains("CANARY_FILE_BODY_9f3a"))
        XCTAssertFalse(snapshot.textualSummary().contains("outside-secret"))
        XCTAssertEqual(snapshot.executableFindings, 0)
    }

    func testAgentLayoutsAreMetadataOnlyAndCachesStayInactionable() async throws {
        let root = try makeTemp()
        defer { remove(root) }
        try write("CANARY_TRANSCRIPT", root.appendingPathComponent(".claude/projects/alpha/session.jsonl"))
        try write("old", root.appendingPathComponent(".claude/projects/alpha/session.orphaned-1.jsonl"))
        try write("memory", root.appendingPathComponent(".claude/projects/alpha/memory/MEMORY.md"))
        try write("{}", root.appendingPathComponent(".claude/settings.json"))
        try write("secret", root.appendingPathComponent(".claude/.credentials.json"))
        try write("checkpoint", root.appendingPathComponent(".claude/file-history/sess/file"))
        try write("CANARY_CODEX_HISTORY", root.appendingPathComponent(".codex/history.jsonl"))
        try write("auth", root.appendingPathComponent(".codex/auth.json"))
        try write("config", root.appendingPathComponent(".codex/config.toml"))
        try write("thread", root.appendingPathComponent(".codex/sessions/2026/12/01/rollout.jsonl"))
        try write("draft", root.appendingPathComponent("claude-501/demo/session/scratchpad/draft.txt"))
        try write("not-a-scratchpad", root.appendingPathComponent("scratchpad/note.txt"))
        try write("package", root.appendingPathComponent("node_modules/leftpad/index.js"))
        try write("token", root.appendingPathComponent("node_modules/.env"))
        try write("ref: refs/heads/main", root.appendingPathComponent(".git/HEAD"))
        try write("keep", root.appendingPathComponent(".env"))

        let snapshot = await SessionScanner().scan(rootPath: root.path)
        let summary = snapshot.textualSummary()
        XCTAssertFalse(summary.contains("CANARY_TRANSCRIPT"))
        XCTAssertFalse(summary.contains("CANARY_CODEX_HISTORY"))
        XCTAssertFalse(summary.contains("token"))
        let claude = try XCTUnwrap(snapshot.agents.first { $0.family == .claudeCode && $0.layout == .stateHome })
        XCTAssertEqual(claude.counts.first { $0.label == "Project directories" }?.value, 1)
        XCTAssertEqual(claude.counts.first { $0.label == "Transcript files" }?.value, 1)
        XCTAssertEqual(claude.counts.first { $0.label == "Superseded transcript files" }?.value, 1)
        XCTAssertEqual(claude.counts.first { $0.label == "Checkpoint directories" }?.value, 1)
        XCTAssertEqual(claude.counts.first { $0.label == "Memory directories" }?.value, 1)
        XCTAssertNil(claude.version)
        let codex = try XCTUnwrap(snapshot.agents.first { $0.family == .codex && $0.layout == .stateHome })
        XCTAssertEqual(codex.counts.first { $0.label == "JSONL files under sessions" }?.value, 1)
        XCTAssertTrue(codex.evidence.contains { $0.code == "agent.codex.session-directory-unconfirmed" })
        XCTAssertTrue(snapshot.agents.contains { $0.layout == .scratchpad })
        XCTAssertFalse(snapshot.agents.contains { $0.layout == .scratchpad && $0.relativePath == "scratchpad" })
        XCTAssertTrue(snapshot.findings.contains { $0.relativePath == "node_modules" && $0.state == .reviewRequired })
        XCTAssertTrue(snapshot.findings.contains { $0.relativePath == "node_modules/.env" && $0.state == .retained })
        XCTAssertTrue(snapshot.findings.contains { $0.relativePath == ".git" && $0.kind == .sourceControlDirectory })
        XCTAssertTrue(snapshot.findings.contains { $0.relativePath == ".env" && $0.kind == .credentialFile })
        let plan = CleanupPlanFactory.make(findings: snapshot.findings, excludedPaths: ["node_modules"])
        XCTAssertEqual(plan.executableCount, 0)
        XCTAssertFalse(plan.findings.contains { $0.relativePath == "node_modules" || $0.relativePath == "node_modules/.env" })
        XCTAssertTrue(plan.findings.contains { $0.relativePath == ".env" })
    }

    func testDeniedDirectoryAndBudgetsStayPartial() async throws {
        let root = try makeTemp()
        defer { remove(root) }
        let blocked = root.appendingPathComponent("blocked")
        try FileManager.default.createDirectory(at: blocked, withIntermediateDirectories: true)
        try Data("hidden".utf8).write(to: blocked.appendingPathComponent("secret"))
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: blocked.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: blocked.path) }
        try write("visible", root.appendingPathComponent("visible"))
        try write("deep", root.appendingPathComponent("nest/child"))

        let denied = await SessionScanner().scan(rootPath: root.path)
        XCTAssertTrue(denied.gaps.contains(.accessDenied(path: "blocked")))
        XCTAssertFalse(denied.isComplete)
        XCTAssertFalse(denied.textualSummary().contains("hidden"))
        XCTAssertGreaterThan(denied.totals.uniqueLogicalBytes, 0)

        let missing = await SessionScanner().scan(rootPath: root.appendingPathComponent("absent").path)
        XCTAssertFalse(missing.isComplete)
        XCTAssertEqual(missing.visitedEntries, 0)

        let capped = await SessionScanner().scan(
            rootPath: root.path,
            budget: ScanBudget(maxEntries: 1, maxDepth: 64, maxDirectoryWorkers: 2)
        )
        XCTAssertTrue(capped.gaps.contains(.entryBudget))
        XCTAssertEqual(capped.visitedEntries, 1)
        XCTAssertEqual(capped.totals.regularNames, 0)

        let shallow = await SessionScanner().scan(
            rootPath: root.path,
            budget: ScanBudget(maxEntries: 100, maxDepth: 0, maxDirectoryWorkers: 1)
        )
        XCTAssertTrue(shallow.gaps.contains(.depthBudget))
        XCTAssertEqual(shallow.totals.regularNames, 0)
    }

    func testCancellationAndWorkerCap() async throws {
        let root = try makeTemp()
        defer { remove(root) }
        for index in 0..<6 {
            try write("x", root.appendingPathComponent("dir\(index)/file"))
        }
        let observed = Mutex(0)
        let peak = Mutex(0)
        let hooks = ScanHooks(
            beforeList: {
                observed.withLock { value in
                    value += 1
                    let current = value
                    peak.withLock { highest in
                        if current > highest { highest = current }
                    }
                }
                Thread.sleep(forTimeInterval: 0.05)
            },
            afterList: {
                observed.withLock { $0 -= 1 }
            }
        )
        let snapshot = await SessionScanner().scan(
            rootPath: root.path,
            budget: ScanBudget(maxEntries: 100_000, maxDepth: 8, maxDirectoryWorkers: 8),
            hooks: hooks
        )
        XCTAssertLessThanOrEqual(snapshot.peakDirectoryWorkers, 2)
        XCTAssertLessThanOrEqual(peak.withLock { $0 }, 2)
        XCTAssertFalse(snapshot.gaps.contains(.cancelled))

        let cancelled = await SessionScanner().scan(rootPath: root.path, shouldStop: { true })
        XCTAssertTrue(cancelled.gaps.contains(.cancelled))
        XCTAssertFalse(cancelled.isComplete)
    }

    func testRootSymlinkIsFollowedOnce() async throws {
        let real = try makeTemp()
        defer { remove(real) }
        let linkParent = try makeTemp()
        defer { remove(linkParent) }
        try Data(Data(repeating: 0x62, count: 32)).write(to: real.appendingPathComponent("payload"))
        let link = linkParent.appendingPathComponent("alias")
        XCTAssertEqual(symlink(real.path, link.path), 0)
        let snapshot = await SessionScanner().scan(rootPath: link.path)
        XCTAssertEqual(snapshot.totals.uniqueLogicalBytes, 32)
        let followed = snapshot.notes.compactMap { note -> String? in
            if case .rootSymlinkFollowed(let path) = note { return path }
            return nil
        }
        XCTAssertEqual(
            followed.map { URL(fileURLWithPath: $0).resolvingSymlinksInPath().path },
            [real.resolvingSymlinksInPath().path]
        )
        XCTAssertTrue(snapshot.isComplete)
    }

    func testSettingsFilePermissionsSchemaAndSymlinkRefusal() throws {
        let directory = try makeTemp()
        defer { remove(directory) }
        let store = GrantStore(directory: directory)
        XCTAssertEqual(store.load(), .missing)
        var state = PersistedState.empty
        state.grants = [Grant(id: UUID(), path: "/tmp/example", createdAt: Date(timeIntervalSince1970: 1_700_000_000))]
        try store.save(state)
        let reloaded = store.load()
        guard case .ready(let ready) = reloaded else {
            return XCTFail("expected settings to reload")
        }
        XCTAssertEqual(ready.grants.map(\.path), ["/tmp/example"])
        let fileMode = try posixMode(store.fileURL.path)
        let directoryMode = try posixMode(directory.path)
        XCTAssertEqual(fileMode & 0o777, 0o600)
        XCTAssertEqual(directoryMode & 0o777, 0o700)

        let replacement = directory.appendingPathComponent("state.json")
        try FileManager.default.removeItem(at: replacement)
        try Data(#"{"schemaVersion":2,"other":true}"#.utf8).write(to: replacement)
        XCTAssertEqual(store.load(), .unsupportedSchema(2))
        XCTAssertThrowsError(try store.save(state)) { error in
            XCTAssertEqual(error as? StoreError, .refusingToOverwriteUnsupportedSchema)
        }
        let preserved = try String(contentsOf: replacement, encoding: .utf8)
        XCTAssertTrue(preserved.contains("\"schemaVersion\" : 2") || preserved.contains("\"schemaVersion\":2") || preserved.contains("\"schemaVersion\": 2"))

        try FileManager.default.removeItem(at: replacement)
        let elsewhere = directory.appendingPathComponent("elsewhere.json")
        try Data("keep".utf8).write(to: elsewhere)
        XCTAssertEqual(symlink(elsewhere.path, replacement.path), 0)
        XCTAssertThrowsError(try store.save(state))
        XCTAssertEqual(try String(contentsOf: elsewhere, encoding: .utf8), "keep")
    }

    func testActivityLogDropsOldestPastCapacity() {
        var events: [ActivityEvent] = []
        for index in 0..<105 {
            events = ActivityLog.appended(
                events,
                ActivityEvent(id: UUID(), at: Date(timeIntervalSince1970: TimeInterval(index)), kind: "scanFinished", rootPath: "/tmp", summary: "count \(index)")
            )
        }
        XCTAssertEqual(events.count, 100)
        XCTAssertEqual(events.first?.summary, "count 5")
        XCTAssertEqual(events.last?.summary, "count 104")
        XCTAssertFalse(events.contains { $0.summary.contains("CANARY") })
    }

    private func regular(path: String, identity: FileIdentity, logical: Int64, allocated: Int64?) -> CatalogEntry {
        CatalogEntry(
            relativePath: path,
            name: URL(fileURLWithPath: path).lastPathComponent,
            identity: identity,
            kind: .regular,
            logicalBytes: logical,
            allocatedBytes: allocated,
            linkCount: 1,
            depth: 1
        )
    }

    private func finding(path: String, kind: FindingKind, state: LifecycleState) -> Finding {
        Finding(
            id: path,
            relativePath: path,
            kind: kind,
            state: state,
            reasons: [Reason(code: "test", detail: "test")],
            itemCount: 1,
            namedLogicalBytes: 10,
            namedAllocatedBytes: 10,
            allocationComplete: true,
            sharedLink: false,
            action: .unavailable(Reason(code: "action.unavailable.mutation-not-qualified", detail: "unavailable")),
            identity: FileIdentity(device: 1, inode: UInt64(bitPattern: Int64(path.hashValue))),
            ruleVersion: CustosContract.ruleVersion
        )
    }

    private func write(_ contents: String, _ url: URL) throws {
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data(contents.utf8).write(to: url)
    }

    private func makeTemp() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("custos-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    private func remove(_ url: URL) {
        try? FileManager.default.removeItem(at: url)
    }

    private func posixMode(_ path: String) throws -> Int {
        let attributes = try FileManager.default.attributesOfItem(atPath: path)
        return attributes[.posixPermissions] as? Int ?? -1
    }

    private func link(_ source: String, _ destination: String) throws {
        if Darwin.link(source, destination) != 0 {
            throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
        }
    }
}

private extension ScanSnapshot {
    var executableFindings: Int {
        findings.filter(\.action.isExecutable).count
    }
}
