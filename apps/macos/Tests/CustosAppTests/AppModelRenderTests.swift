import AppKit
import CustosBridge
import SwiftUI
import XCTest

@testable import Custos

@MainActor
final class AppModelRenderTests: XCTestCase {
    private var cleanup: [URL] = []

    override class func setUp() {
        super.setUp()
        setenv("CUSTOS_TEST_ISOLATION", "1", 1)
    }

    func testDefaultSettingsFolderIsNeverTheRealOneUnderTest() throws {
        let saved = ProcessInfo.processInfo.environment["CUSTOS_STATE_DIR"]
        unsetenv("CUSTOS_STATE_DIR")
        defer { if let saved { setenv("CUSTOS_STATE_DIR", saved, 1) } }
        XCTAssertNil(AppModel.defaultStateDirectory())
        let model = AppModel(stateDirectory: AppModel.defaultStateDirectory())
        XCTAssertFalse(model.view.canPersist)
        XCTAssertTrue(model.blockingError?.contains("nothing will be saved") ?? false)
        let isolated = try makeTemp()
        setenv("CUSTOS_STATE_DIR", isolated.path, 1)
        XCTAssertEqual(AppModel.defaultStateDirectory()?.path, isolated.path)
        unsetenv("CUSTOS_STATE_DIR")
    }

    override func tearDown() async throws {
        for url in cleanup {
            try? FileManager.default.removeItem(at: url)
        }
        cleanup.removeAll()
        try await super.tearDown()
    }

    private func makeTemp() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("custos-app-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        cleanup.append(url)
        return url
    }

    private func write(_ contents: String, _ url: URL) throws {
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data(contents.utf8).write(to: url)
    }

    private func render(_ model: AppModel, section: AppSection) throws -> NSBitmapImageRep {
        model.section = section
        let hosting = NSHostingView(rootView: RootView(model: model))
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 1100, height: 720),
            styleMask: [.titled, .resizable],
            backing: .buffered,
            defer: false
        )
        window.appearance = NSAppearance(named: .aqua)
        hosting.sizingOptions = []
        hosting.frame = NSRect(x: 0, y: 0, width: 1100, height: 720)
        window.contentView = hosting
        hosting.layoutSubtreeIfNeeded()
        window.displayIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(0.3))
        hosting.layoutSubtreeIfNeeded()
        let bounds = hosting.bounds
        let bitmap = try XCTUnwrap(hosting.bitmapImageRepForCachingDisplay(in: bounds))
        hosting.cacheDisplay(in: bounds, to: bitmap)
        if let directory = ProcessInfo.processInfo.environment["CUSTOS_RENDER_DIR"], directory.hasPrefix("/") {
            let data = try XCTUnwrap(bitmap.representation(using: .png, properties: [:]))
            try data.write(to: URL(fileURLWithPath: directory).appendingPathComponent("\(section.rawValue).png"))
        }
        return bitmap
    }

    private func largeTree() throws -> URL {
        let tree = try makeTemp()
        for directory in 0..<30 {
            let folder = tree.appendingPathComponent("d\(directory)", isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            for file in 0..<500 {
                FileManager.default.createFile(atPath: folder.appendingPathComponent("f\(file)").path, contents: nil)
            }
        }
        return tree
    }

    func testQuittingDuringAScanCancelsItAndWaitsForTheWorkers() async throws {
        let model = AppModel(stateDirectory: try makeTemp())
        let tree = try largeTree()
        model.addGrant(path: tree.path)
        model.scanSelected()
        XCTAssertTrue(model.isScanning)
        XCTAssertNotNil(model.view.scanningGrantId)
        let finished = expectation(description: "termination reply")
        let started = Date()
        let waiting = model.prepareForTermination { outcome in
            XCTAssertEqual(outcome, .workersFinished)
            finished.fulfill()
        }
        XCTAssertTrue(waiting)
        XCTAssertFalse(model.isScanning)
        XCTAssertNil(model.view.scanningGrantId)
        await fulfillment(of: [finished], timeout: 5)
        XCTAssertLessThan(Date().timeIntervalSince(started), AppModel.terminationGraceSeconds - 0.5)
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertNil(model.selectedSnapshot)
        XCTAssertTrue(model.activity.contains { $0.summary == "Scan cancelled before a new result was kept." })
        model.scanSelected()
        XCTAssertFalse(model.isScanning)
    }

    func testQuittingRightAfterCancelStillWaitsForTheCancelledScan() async throws {
        let model = AppModel(stateDirectory: try makeTemp())
        model.addGrant(path: try largeTree().path)
        model.scanSelected()
        model.cancelScan()
        XCTAssertFalse(model.isScanning)
        XCTAssertEqual(model.outstandingScanJobs, 1)
        let finished = expectation(description: "termination reply")
        let started = Date()
        XCTAssertTrue(model.prepareForTermination { outcome in
            XCTAssertEqual(outcome, .workersFinished)
            finished.fulfill()
        })
        await fulfillment(of: [finished], timeout: 5)
        XCTAssertLessThan(Date().timeIntervalSince(started), AppModel.terminationGraceSeconds - 0.5)
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertEqual(model.outstandingScanJobs, 0)
        XCTAssertNil(model.selectedSnapshot)
    }

    func testQuittingRightAfterRevokeStillWaitsForTheScan() async throws {
        let model = AppModel(stateDirectory: try makeTemp())
        model.addGrant(path: try largeTree().path)
        let grant = try XCTUnwrap(model.selectedGrantID)
        model.scanSelected()
        model.revoke(id: grant)
        XCTAssertFalse(model.isScanning)
        XCTAssertTrue(model.grants.isEmpty)
        XCTAssertEqual(model.outstandingScanJobs, 1)
        let finished = expectation(description: "termination reply")
        XCTAssertTrue(model.prepareForTermination { outcome in
            XCTAssertEqual(outcome, .workersFinished)
            finished.fulfill()
        })
        await fulfillment(of: [finished], timeout: 5)
        XCTAssertEqual(model.lastTerminationOutcome, .workersFinished)
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertEqual(model.outstandingScanJobs, 0)
        XCTAssertTrue(model.snapshots.isEmpty)
    }

    func testQuitTimeoutIsReportedAsUnconfirmedNotAsFinished() async throws {
        let queue = DispatchQueue(label: "custos.test.scan")
        let gate = DispatchSemaphore(value: 0)
        queue.async { gate.wait() }
        let model = AppModel(stateDirectory: try makeTemp(), scanQueue: queue, terminationGrace: 0.3)
        model.addGrant(path: try largeTree().path)
        model.scanSelected()
        XCTAssertEqual(model.outstandingScanJobs, 1)
        let replied = expectation(description: "termination reply")
        var observed: TerminationOutcome?
        XCTAssertTrue(model.prepareForTermination { outcome in
            observed = outcome
            replied.fulfill()
        })
        await fulfillment(of: [replied], timeout: 3)
        XCTAssertEqual(observed, .timedOut)
        XCTAssertEqual(model.lastTerminationOutcome, .timedOut)
        XCTAssertEqual(model.outstandingScanJobs, 1)
        gate.signal()
        for _ in 0..<300 where model.outstandingScanJobs > 0 {
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertEqual(model.outstandingScanJobs, 0)
        XCTAssertEqual(model.lastTerminationOutcome, .timedOut)
        XCTAssertNil(model.selectedSnapshot)
    }

    func testQuittingWhileIdleTerminatesImmediately() throws {
        let model = AppModel(stateDirectory: try makeTemp())
        XCTAssertFalse(model.prepareForTermination { _ in XCTFail("an idle app must not wait") })
        XCTAssertTrue(model.isTerminating)
    }

    func testEmptyProductShellRendersWithoutGrantOrScan() throws {
        let model = AppModel(stateDirectory: try makeTemp())
        XCTAssertTrue(model.grants.isEmpty)
        XCTAssertNil(model.selectedSnapshot)
        for section in AppSection.allCases {
            let bitmap = try render(model, section: section)
            XCTAssertGreaterThan(bitmap.pixelsWide, 0, section.rawValue)
            XCTAssertGreaterThan(bitmap.pixelsHigh, 0, section.rawValue)
        }
    }

    func testStatusLineFollowsTheSharedScanLifecycle() async throws {
        let model = AppModel(stateDirectory: try makeTemp())
        XCTAssertEqual(model.statusLine, "No folder granted")
        let tree = try makeTemp()
        try write("x", tree.appendingPathComponent("a"))
        model.addGrant(path: tree.path)
        let name = tree.lastPathComponent
        XCTAssertEqual(model.statusLine, "\(name): not scanned in this session")
        model.scanSelected()
        XCTAssertTrue(model.statusLine.hasPrefix("Scanning \(name): visited"))
        for _ in 0..<500 where model.selectedSnapshot == nil {
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertEqual(model.statusLine, "\(name): visited 2 entries, complete")
    }

    private func modelWithManyFindings(_ count: Int) async throws -> AppModel {
        let tree = try makeTemp()
        for index in 0..<count {
            try write("x", tree.appendingPathComponent("project-\(index)/.env"))
        }
        let model = AppModel(stateDirectory: try makeTemp())
        model.addGrant(path: tree.path)
        model.scanSelected()
        for _ in 0..<500 where model.selectedSnapshot == nil {
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertEqual(model.selectedSnapshot?.findings.count, count)
        return model
    }

    private func requiredSize(_ model: AppModel, _ section: AppSection) -> (fitting: NSSize, intrinsic: NSSize) {
        model.section = section
        let hosting = NSHostingView(rootView: RootView(model: model))
        hosting.frame = NSRect(x: 0, y: 0, width: 1100, height: 720)
        hosting.layoutSubtreeIfNeeded()
        return (hosting.fittingSize, hosting.intrinsicContentSize)
    }

    func testNoPaneRequiresAWindowTallerThanASmallScreen() async throws {
        let model = try await modelWithManyFindings(400)
        var report: [String] = []
        for section in AppSection.allCases {
            let size = requiredSize(model, section)
            report.append("\(section.rawValue): fitting \(size.fitting) intrinsic \(size.intrinsic)")
        }
        let cleanup = requiredSize(model, .cleanup)
        XCTAssertLessThanOrEqual(cleanup.fitting.height, 800, report.joined(separator: "; "))
        XCTAssertLessThanOrEqual(max(cleanup.intrinsic.height, 0), 800, report.joined(separator: "; "))
    }

    func testModelScansThroughTheRustCoreAndEveryPaneRenders() async throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        try write("{}", tree.appendingPathComponent(".claude/settings.json"))
        try write("", tree.appendingPathComponent(".claude/projects/demo/session.jsonl"))
        try write("x", tree.appendingPathComponent("node_modules/pkg/index.js"))
        try write("x", tree.appendingPathComponent(".env"))
        try write("x", tree.appendingPathComponent(".git/HEAD"))
        try write("hello", tree.appendingPathComponent("src/main.rs"))
        let model = AppModel(stateDirectory: state)
        XCTAssertTrue(model.isAvailable)
        XCTAssertNil(model.blockingError)
        model.addGrant(path: tree.path)
        XCTAssertEqual(model.grants.count, 1)
        XCTAssertEqual(model.selectedGrantID, model.grants.first?.id)
        model.scanSelected()
        XCTAssertTrue(model.isScanning)
        for _ in 0..<500 where model.selectedSnapshot == nil {
            try await Task.sleep(for: .milliseconds(10))
        }
        let snapshot = try XCTUnwrap(model.selectedSnapshot)
        XCTAssertFalse(model.isScanning)
        XCTAssertTrue(snapshot.isComplete)
        XCTAssertEqual(snapshot.agents.first?.family, .claudeCode)
        let grantID = try XCTUnwrap(model.selectedGrantID)
        let plan = try XCTUnwrap(model.plan(for: grantID))
        XCTAssertEqual(plan.executableCount, 0)
        let cache = try XCTUnwrap(plan.findings.first { $0.relativePath == "node_modules" })
        model.exclude(finding: cache, grantID: grantID)
        XCTAssertEqual(model.plan(for: grantID)?.excludedCount, 1)
        XCTAssertEqual(model.activity.first?.kind, "scanFinished")
        for section in AppSection.allCases {
            let bitmap = try render(model, section: section)
            XCTAssertEqual(bitmap.pixelsWide > 0 && bitmap.pixelsHigh > 0, true, section.rawValue)
        }
        let exclusion = try XCTUnwrap(model.exclusions(for: grantID).first)
        model.removeExclusion(exclusion)
        model.revoke(id: grantID)
        XCTAssertTrue(model.grants.isEmpty)
        XCTAssertNil(model.selectedSnapshot)
    }

    private func waitUntilIdle(_ model: AppModel) async throws {
        for _ in 0..<500 where model.isScanning || model.outstandingScanJobs > 0 {
            try await Task.sleep(for: .milliseconds(10))
        }
        XCTAssertFalse(model.isScanning)
        XCTAssertEqual(model.outstandingScanJobs, 0)
    }

    private func scan(_ model: AppModel, grant: Int64) async throws -> ScanSnapshot {
        model.selectedGrantID = grant
        model.scanSelected()
        try await waitUntilIdle(model)
        return try XCTUnwrap(model.snapshots[grant])
    }

    func testClassExclusionHidesOnlyThePreviewAndSurvivesRelaunch() async throws {
        let state = try makeTemp()
        let first = try makeTemp()
        let second = try makeTemp()
        for tree in [first, second] {
            try write("x", tree.appendingPathComponent(".env"))
            try write("x", tree.appendingPathComponent("node_modules/pkg/index.js"))
        }
        do {
            let model = AppModel(stateDirectory: state)
            model.addGrant(path: first.path)
            let firstID = try XCTUnwrap(model.selectedGrantID)
            model.addGrant(path: second.path)
            let secondID = try XCTUnwrap(model.selectedGrantID)
            _ = try await scan(model, grant: firstID)
            _ = try await scan(model, grant: secondID)
            model.selectedGrantID = firstID
            model.excludeClass(.credentialFile, grantID: firstID, allFolders: false)
            let firstPlan = try XCTUnwrap(model.plans[firstID])
            XCTAssertFalse(firstPlan.findings.contains { $0.kind == .credentialFile })
            XCTAssertEqual(firstPlan.excludedByClass, 1)
            XCTAssertTrue(model.snapshots[firstID]?.findings.contains { $0.kind == .credentialFile && $0.state == .retained } ?? false)
            XCTAssertTrue(model.plans[secondID]?.findings.contains { $0.kind == .credentialFile } ?? false)
            model.excludeClass(.packageOrBuildDirectory, grantID: firstID, allFolders: true)
            XCTAssertEqual(model.plans[secondID]?.preview.previewRevision, model.view.previewRevision)
            XCTAssertFalse(model.plans[secondID]?.findings.contains { $0.kind == .packageOrBuildDirectory } ?? true)
            XCTAssertEqual(model.classExclusions.map(model.scopeTitle), [first.path, "All folders"])
            XCTAssertEqual(model.classExclusions.map(model.classTitle), ["Credential files", "Package and build folders"])
            for section in [AppSection.cleanup, .settings] {
                let bitmap = try render(model, section: section)
                XCTAssertGreaterThan(bitmap.pixelsWide, 0)
            }
            let scoped = try XCTUnwrap(model.classExclusions.first { $0.grantId == firstID })
            model.removeClassExclusion(scoped)
            XCTAssertTrue(model.plans[firstID]?.findings.contains { $0.kind == .credentialFile } ?? false)
            XCTAssertEqual(model.classExclusions.count, 1)
        }
        let relaunched = AppModel(stateDirectory: state)
        XCTAssertEqual(relaunched.classExclusions.map(\.kind), ["packageOrBuildDirectory"])
        XCTAssertNil(relaunched.classExclusions.first?.grantId)
    }

    func testPreviewFreshnessFollowsTheFolderAndExclusionsWithoutRescanning() async throws {
        let model = AppModel(stateDirectory: try makeTemp())
        let tree = try makeTemp()
        try write("x", tree.appendingPathComponent(".env"))
        try write("x", tree.appendingPathComponent(".git/HEAD"))
        model.addGrant(path: tree.path)
        let grantID = try XCTUnwrap(model.selectedGrantID)
        XCTAssertEqual(model.plan(for: grantID)?.preview.validity, .noScan)
        _ = try await scan(model, grant: grantID)
        let scanned = try XCTUnwrap(model.plans[grantID])
        XCTAssertEqual(scanned.preview.validity, .current)
        XCTAssertEqual(scanned.preview.coverage, .complete)
        XCTAssertEqual(model.selectedCoverageSummary, "Complete for the granted folder, within the scan limits.")
        XCTAssertNotNil(scanned.preview.notWatched)
        XCTAssertFalse(scanned.preview.executionEligible)
        let scansBefore = model.activity.filter { $0.kind == "scanFinished" }.count
        model.excludeClass(.credentialFile, grantID: grantID, allFolders: false)
        let recalculated = try XCTUnwrap(model.plans[grantID])
        XCTAssertEqual(recalculated.preview.snapshotId, scanned.preview.snapshotId)
        XCTAssertEqual(recalculated.preview.previewRevision, model.view.previewRevision)
        XCTAssertEqual(model.activity.filter { $0.kind == "scanFinished" }.count, scansBefore)

        let original = try XCTUnwrap(FileManager.default.attributesOfItem(atPath: tree.path)[.posixPermissions] as? Int)
        try FileManager.default.setAttributes([.posixPermissions: 0o500], ofItemAtPath: tree.path)
        model.recheckPreview(grantID)
        try FileManager.default.setAttributes([.posixPermissions: original], ofItemAtPath: tree.path)
        let locked = try XCTUnwrap(model.plans[grantID])
        XCTAssertEqual(locked.preview.validity, .outdated)
        XCTAssertTrue(locked.preview.problems.contains { $0.code == "freshness.root-permissions-changed" })
        XCTAssertTrue(model.statusLine.hasSuffix("entries, outdated, scan again"), model.statusLine)
        XCTAssertFalse(model.statusLine.contains("complete"), model.statusLine)
        XCTAssertEqual(model.selectedCoverageSummary, "Outdated. Scan again before relying on these results.")
        let revision = model.view.previewRevision
        let bitmap = try render(model, section: .cleanup)
        XCTAssertGreaterThan(bitmap.pixelsWide, 0)
        XCTAssertEqual(model.plans[grantID]?.preview.validity, .current)
        _ = try render(model, section: .settings)
        _ = try render(model, section: .agents)
        XCTAssertEqual(model.view.previewRevision, revision)

        model.revoke(id: grantID)
        XCTAssertNil(model.plans[grantID])
        XCTAssertGreaterThan(model.view.previewRevision, revision)
    }

    func testRevokingDuringALiveScanAndTwoDeniedRootsKeepCoverageHonest() async throws {
        let state = try makeTemp()
        let live = try largeTree()
        try write("x", live.appendingPathComponent("project/.env"))
        let deniedRoot = try makeTemp()
        let partlyDenied = try makeTemp()
        try write("x", partlyDenied.appendingPathComponent("open/readme"))
        let locked = partlyDenied.appendingPathComponent("locked", isDirectory: true)
        try write("x", locked.appendingPathComponent("secret"))
        try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: deniedRoot.path)
        try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: locked.path)
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: deniedRoot.path)
            try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: locked.path)
        }

        let scanQueue = DispatchQueue(label: "custos.test.revoke")
        let model = AppModel(stateDirectory: state, scanQueue: scanQueue)
        model.addGrant(path: live.path)
        let liveID = try XCTUnwrap(model.selectedGrantID)
        model.addGrant(path: deniedRoot.path)
        let deniedID = try XCTUnwrap(model.selectedGrantID)
        model.addGrant(path: partlyDenied.path)
        let partlyDeniedID = try XCTUnwrap(model.selectedGrantID)
        XCTAssertEqual(model.grants.count, 3)
        XCTAssertNil(model.requestError)

        let denied = try await scan(model, grant: deniedID)
        XCTAssertFalse(denied.isComplete)
        XCTAssertEqual(denied.gaps.map(\.kind), ["rootUnavailable"])
        XCTAssertEqual(denied.gaps.first?.code, 13)
        XCTAssertTrue(model.statusLine.hasSuffix(", partial"), model.statusLine)

        let partial = try await scan(model, grant: partlyDeniedID)
        XCTAssertFalse(partial.isComplete)
        XCTAssertEqual(partial.gaps.map(\.kind), ["accessDenied"])
        XCTAssertEqual(partial.gaps.first?.path, "locked")
        XCTAssertGreaterThanOrEqual(partial.visitedEntries, 4)
        XCTAssertTrue(model.statusLine.hasSuffix(", partial"), model.statusLine)
        XCTAssertEqual(model.selectedCoverageSummary, "Partial. Decisions below depend only on what was visited.")

        let first = try await scan(model, grant: liveID)
        XCTAssertTrue(first.isComplete)
        let secret = try XCTUnwrap(model.plan(for: liveID)?.findings.first { $0.relativePath == "project/.env" })
        model.exclude(finding: secret, grantID: liveID)
        XCTAssertEqual(model.exclusions(for: liveID).count, 1)
        let livePath = try XCTUnwrap(model.grants.first { $0.id == liveID }?.path)

        model.selectedGrantID = liveID
        scanQueue.suspend()
        model.scanSelected()
        XCTAssertTrue(model.isScanning)
        XCTAssertEqual(model.view.scanningGrantId, liveID)
        XCTAssertEqual(model.outstandingScanJobs, 1)
        model.revoke(id: liveID)
        XCTAssertFalse(model.isScanning)
        scanQueue.resume()
        XCTAssertEqual(Set(model.grants.map(\.id)), [deniedID, partlyDeniedID])
        XCTAssertNil(model.snapshots[liveID])
        XCTAssertNil(model.plan(for: liveID))
        XCTAssertTrue(model.exclusions(for: liveID).isEmpty)
        let revokedAt = try XCTUnwrap(model.activity.first)
        XCTAssertEqual(revokedAt.kind, "grantRevoked")
        XCTAssertEqual(revokedAt.rootPath, livePath)

        try await waitUntilIdle(model)
        try await Task.sleep(for: .milliseconds(200))
        XCTAssertNil(model.snapshots[liveID])
        XCTAssertEqual(model.activity.first, revokedAt)
        XCTAssertFalse(model.activity.contains { $0.rootPath == livePath && $0.id > revokedAt.id })
        XCTAssertEqual(model.snapshots[deniedID], denied)
        XCTAssertEqual(model.snapshots[partlyDeniedID], partial)

        model.selectedGrantID = liveID
        XCTAssertNil(model.selectedGrant)
        model.scanSelected()
        XCTAssertFalse(model.isScanning)
        XCTAssertEqual(model.outstandingScanJobs, 0)

        let reopened = AppModel(stateDirectory: state)
        XCTAssertEqual(Set(reopened.grants.map(\.id)), [deniedID, partlyDeniedID])
        XCTAssertTrue(reopened.exclusions(for: liveID).isEmpty)
        XCTAssertTrue(reopened.activity.contains { $0.id == revokedAt.id && $0.kind == "grantRevoked" })
    }

    func testCancellingFromTheModelLeavesNoResult() async throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        for directory in 0..<30 {
            let folder = tree.appendingPathComponent("d\(directory)", isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            for file in 0..<500 {
                FileManager.default.createFile(atPath: folder.appendingPathComponent("f\(file)").path, contents: nil)
            }
        }
        let model = AppModel(stateDirectory: state)
        model.addGrant(path: tree.path)
        model.scanSelected()
        model.cancelScan()
        XCTAssertFalse(model.isScanning)
        try await Task.sleep(for: .milliseconds(800))
        XCTAssertNil(model.selectedSnapshot)
        XCTAssertFalse(model.isScanning)
        XCTAssertTrue(model.activity.contains { $0.summary == "Scan cancelled before a new result was kept." })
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

    func testMoveRestoreAndOccupiedDestinationThroughTheAppModel() async throws {
        let state = try makeTemp()
        let tree = try makeTemp()
        let entry = try writeGoCache(in: tree)
        let model = AppModel(stateDirectory: state)
        model.addGrant(path: tree.path)
        let grantID = try XCTUnwrap(model.selectedGrantID)
        _ = try await scan(model, grant: grantID)
        let finding = try XCTUnwrap(model.plan(for: grantID)?.findings.first { $0.kind == .goBuildCacheEntry })
        XCTAssertTrue(model.canMoveFinding(finding, grantID: grantID))
        XCTAssertNil(model.moveConflictReason(grantID: grantID))
        XCTAssertFalse(model.plan(for: grantID)?.preview.executionEligible ?? true)

        model.moveFinding(finding, grantID: grantID)
        let moved = try XCTUnwrap(model.mutationOutcomesByFindingID[finding.id])
        XCTAssertEqual(moved.status, .moved)
        let itemID = try XCTUnwrap(moved.custodyItemId)
        XCTAssertFalse(FileManager.default.fileExists(atPath: entry.path))
        XCTAssertEqual(model.custodyItems.first?.id, itemID)
        XCTAssertEqual(model.custodyItems.first?.state, .custodyConfirmed)
        let settings = try render(model, section: .settings)
        XCTAssertGreaterThan(settings.pixelsWide, 0)

        try write("old-cache-bytes", entry)
        try touchMtime(entry, stamp: "202001010000")
        model.restoreCustody(itemID: itemID)
        let occupied = try XCTUnwrap(model.mutationOutcomesByCustodyID[itemID])
        XCTAssertEqual(occupied.status, .occupiedIdentical)
        XCTAssertTrue(occupied.detail.contains("occupied"))
        XCTAssertEqual(model.custodyItems.first?.state, .occupiedIdentical)

        try FileManager.default.removeItem(at: entry)
        model.restoreCustody(itemID: itemID)
        XCTAssertEqual(model.mutationOutcomesByCustodyID[itemID]?.status, .restored)
        XCTAssertTrue(FileManager.default.fileExists(atPath: entry.path))
        XCTAssertEqual(try String(contentsOf: entry, encoding: .utf8), "old-cache-bytes")
        let cleanup = try render(model, section: .cleanup)
        XCTAssertGreaterThan(cleanup.pixelsWide, 0)
    }

    func testOutdatedPreviewBlocksMoveUntilScanAgain() async throws {
        let model = AppModel(stateDirectory: try makeTemp())
        let tree = try makeTemp()
        _ = try writeGoCache(in: tree)
        model.addGrant(path: tree.path)
        let grantID = try XCTUnwrap(model.selectedGrantID)
        _ = try await scan(model, grant: grantID)
        let finding = try XCTUnwrap(model.plans[grantID]?.findings.first { $0.kind == .goBuildCacheEntry })
        XCTAssertTrue(model.canMoveFinding(finding, grantID: grantID))

        let original = try XCTUnwrap(FileManager.default.attributesOfItem(atPath: tree.path)[.posixPermissions] as? Int)
        try FileManager.default.setAttributes([.posixPermissions: 0o500], ofItemAtPath: tree.path)
        model.recheckPreview(grantID)
        try FileManager.default.setAttributes([.posixPermissions: original], ofItemAtPath: tree.path)
        XCTAssertEqual(model.plans[grantID]?.preview.validity, .outdated)
        XCTAssertFalse(model.canMoveFinding(finding, grantID: grantID))
        XCTAssertNotNil(model.moveConflictReason(grantID: grantID))
        model.moveFinding(finding, grantID: grantID)
        XCTAssertNil(model.mutationOutcomesByFindingID[finding.id])
        let bitmap = try render(model, section: .cleanup)
        XCTAssertGreaterThan(bitmap.pixelsWide, 0)
    }
}
