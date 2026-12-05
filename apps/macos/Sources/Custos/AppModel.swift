import AppKit
import CustosBridge
import Foundation
import Observation
import SwiftUI

enum AppSection: String, CaseIterable, Identifiable {
    case overview
    case cleanup
    case agents
    case activity
    case settings

    var id: String { rawValue }

    var title: String {
        switch self {
        case .overview: "Overview"
        case .cleanup: "Cleanup"
        case .agents: "AI Agents"
        case .activity: "Activity"
        case .settings: "Settings"
        }
    }

    var symbol: String {
        switch self {
        case .overview: "square.grid.2x2"
        case .cleanup: "tray.and.arrow.down"
        case .agents: "cpu"
        case .activity: "clock"
        case .settings: "gearshape"
        }
    }
}

enum TerminationOutcome: Equatable {
    case workersFinished
    case timedOut
}

enum ScanPhase: Equatable {
    case idle
    case scanning(visited: UInt64)
}

@MainActor
@Observable
final class AppModel {
    static let mainWindowID = "main"
    static let terminationGraceSeconds = 3.0

    var section: AppSection = .overview
    var phase: ScanPhase = .idle
    var selectedGrantID: Int64?
    private(set) var view: SessionView
    private(set) var snapshots: [Int64: ScanSnapshot] = [:]
    private(set) var plans: [Int64: CleanupPlan] = [:]
    private(set) var custodyItems: [CustodyRecord] = []
    private(set) var mutationOutcomesByFindingID: [String: MutationOutcome] = [:]
    private(set) var mutationOutcomesByCustodyID: [Int64: MutationOutcome] = [:]
    private(set) var requestError: String?
    let host: HostFacts?
    let build: BuildInfo?
    let capabilities: [Capability]

    private let engine: CustosEngine?
    @ObservationIgnored private var openMainWindow: OpenWindowAction?
    private(set) var isTerminating = false
    private var activeScan: UUID?
    private var activeScanGrantID: Int64?
    private(set) var outstandingScanJobs = 0
    private let scanQueue: DispatchQueue
    let terminationGrace: TimeInterval
    private(set) var lastTerminationOutcome: TerminationOutcome?

    static func defaultStateDirectory() -> URL? {
        let environment = ProcessInfo.processInfo.environment
        if let override = environment["CUSTOS_STATE_DIR"], override.hasPrefix("/") {
            return URL(fileURLWithPath: override, isDirectory: true)
        }
        if environment["CUSTOS_TEST_ISOLATION"] != nil || NSClassFromString("XCTestCase") != nil {
            return nil
        }
        guard let base = try? FileManager.default.url(
            for: .applicationSupportDirectory,
            in: .userDomainMask,
            appropriateFor: nil,
            create: false
        ) else {
            return nil
        }
        return base.appendingPathComponent("Custos", isDirectory: true)
    }

    init(
        stateDirectory: URL?,
        scanQueue: DispatchQueue = DispatchQueue(label: "custos.scan", qos: .userInitiated),
        terminationGrace: TimeInterval = AppModel.terminationGraceSeconds
    ) {
        self.scanQueue = scanQueue
        self.terminationGrace = terminationGrace
        host = try? CustosEngine.hostFacts()
        build = try? CustosEngine.buildInfo()
        capabilities = (try? CustosEngine.capabilities()) ?? []
        do {
            let engine = try CustosEngine(stateDirectory: stateDirectory)
            self.engine = engine
            view = engine.initialView
            selectedGrantID = engine.initialView.grants.first?.id
            custodyItems = (try? engine.listCustody()) ?? []
        } catch let error as CustosError {
            engine = nil
            view = .empty
            requestError = error.message
        } catch {
            engine = nil
            view = .empty
            requestError = "The Custos core could not start."
        }
    }

    var grants: [Grant] { view.grants }
    var activity: [ActivityEvent] { view.activity }
    var blockingError: String? { view.blockingError ?? requestError }
    var notice: String? { view.notice }
    var isAvailable: Bool { engine != nil }

    var isScanning: Bool {
        if case .scanning = phase { return true }
        return false
    }

    var statusLine: String {
        if case .scanning(let visited) = phase {
            let folder = scanningGrantPath.map { URL(fileURLWithPath: $0).lastPathComponent } ?? "folder"
            return "Scanning \(folder): visited \(visited) entries"
        }
        guard let grant = selectedGrant else {
            return grants.isEmpty ? "No folder granted" : "No folder selected"
        }
        let folder = URL(fileURLWithPath: grant.path).lastPathComponent
        guard let snapshot = snapshots[grant.id] else {
            return "\(folder): not scanned in this session"
        }
        let coverage: String
        if plans[grant.id]?.preview.validity == .outdated {
            coverage = "outdated, scan again"
        } else {
            coverage = snapshot.isComplete ? "complete" : "partial"
        }
        return "\(folder): visited \(snapshot.visitedEntries) entries, \(coverage)"
    }

    private var scanningGrantPath: String? {
        guard let activeScanGrantID else { return nil }
        return grants.first { $0.id == activeScanGrantID }?.path
    }

    func registerWindowOpener(_ action: OpenWindowAction) {
        openMainWindow = action
    }

    func showMainWindow() {
        openMainWindow?(id: Self.mainWindowID)
        NSApplication.shared.activate()
    }

    func prepareForTermination(_ finished: @escaping @MainActor (TerminationOutcome) -> Void) -> Bool {
        guard !isTerminating else { return true }
        isTerminating = true
        guard isScanning || outstandingScanJobs > 0, let engine else { return false }
        if isScanning {
            activeScan = nil
            activeScanGrantID = nil
            phase = .idle
            if let cancelled = try? engine.cancelScan() {
                view = cancelled
            }
        }
        var replied = false
        let reply: @MainActor (TerminationOutcome) -> Void = { outcome in
            guard !replied else { return }
            replied = true
            self.lastTerminationOutcome = outcome
            finished(outcome)
        }
        scanQueue.async(flags: .barrier) {
            Task { @MainActor in reply(.workersFinished) }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + terminationGrace) {
            MainActor.assumeIsolated { reply(.timedOut) }
        }
        return true
    }

    var selectedGrant: Grant? {
        grants.first { $0.id == selectedGrantID }
    }

    var selectedSnapshot: ScanSnapshot? {
        guard let selectedGrantID else { return nil }
        return snapshots[selectedGrantID]
    }

    var selectedCoverageSummary: String? {
        guard let selectedGrantID, let snapshot = snapshots[selectedGrantID] else { return nil }
        if plans[selectedGrantID]?.preview.validity == .outdated {
            return "Outdated. Scan again before relying on these results."
        }
        return snapshot.isComplete ? "Complete for the granted folder, within the scan limits." : "Partial. Decisions below depend only on what was visited."
    }

    func plan(for grantID: Int64) -> CleanupPlan? {
        plans[grantID] ?? (try? engine?.plan(grantID: grantID))
    }

    func exclusions(for grantID: Int64) -> [Exclusion] {
        view.exclusions.filter { $0.grantId == grantID }
    }

    var classExclusions: [ClassExclusion] { view.classExclusions }

    func classTitle(_ exclusion: ClassExclusion) -> String {
        exclusion.findingKind?.classTitle ?? "Unrecognized class \(exclusion.kind)"
    }

    func scopeTitle(_ exclusion: ClassExclusion) -> String {
        guard let grantID = exclusion.grantId else { return "All folders" }
        return grants.first { $0.id == grantID }?.path ?? "A folder that is no longer granted"
    }

    func chooseFolders(startingAt url: URL? = nil) {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = true
        panel.canCreateDirectories = false
        panel.prompt = "Grant Access"
        panel.message = "Custos reads names, sizes, and identifiers in the folders you select. It does not read file contents."
        if let url {
            panel.directoryURL = url
        }
        guard panel.runModal() == .OK else { return }
        for url in panel.urls {
            addGrant(path: url.path)
        }
    }

    func addGrant(path: String) {
        guard let engine else { return }
        perform {
            let added = try engine.addGrant(path: path)
            view = added.view
            selectedGrantID = added.grantId
            refreshPlan(added.grantId)
        }
    }

    func revoke(id: Int64) {
        guard let engine else { return }
        perform {
            if activeScanGrantID == id {
                activeScan = nil
                activeScanGrantID = nil
                phase = .idle
            }
            view = try engine.revokeGrant(id: id)
            snapshots[id] = nil
            plans[id] = nil
            if selectedGrantID == id {
                selectedGrantID = view.grants.first?.id
            }
        }
    }

    func scanSelected() {
        guard let engine, let grant = selectedGrant, !isScanning, !isTerminating else { return }
        let started: ScanStarted
        do {
            started = try engine.beginScan(grantID: grant.id)
        } catch {
            requestError = (error as? CustosError)?.message ?? "The scan could not be started."
            return
        }
        let token = UUID()
        let ticket = started.ticket
        activeScan = token
        activeScanGrantID = ticket.grantId
        view = started.view
        phase = .scanning(visited: 0)
        outstandingScanJobs += 1
        scanQueue.async {
            let result = Result {
                try engine.runScan(ticket) { visited in
                    Task { @MainActor in
                        self.acceptProgress(token: token, visited: visited)
                    }
                }
            }
            Task { @MainActor in
                self.finishScan(token: token, grantID: ticket.grantId, result: result)
            }
        }
    }

    func cancelScan() {
        guard let engine else { return }
        perform {
            activeScan = nil
            activeScanGrantID = nil
            phase = .idle
            view = try engine.cancelScan()
        }
    }

    func exclude(finding: Finding, grantID: Int64) {
        guard let engine else { return }
        perform {
            view = try engine.addExclusion(grantID: grantID, relativePath: finding.relativePath)
            refreshPlan(grantID)
        }
    }

    func removeExclusion(_ exclusion: Exclusion) {
        guard let engine else { return }
        perform {
            view = try engine.removeExclusion(id: exclusion.id)
            refreshPlan(exclusion.grantId)
        }
    }

    func excludeClass(_ kind: FindingKind, grantID: Int64, allFolders: Bool) {
        guard let engine else { return }
        perform {
            view = try engine.addClassExclusion(grantID: grantID, allFolders: allFolders, kind: kind)
            refreshPlan(grantID)
        }
    }

    func removeClassExclusion(_ exclusion: ClassExclusion) {
        guard let engine else { return }
        perform {
            view = try engine.removeClassExclusion(id: exclusion.id)
        }
    }

    func recheckPreview(_ grantID: Int64) {
        guard grants.contains(where: { $0.id == grantID }) else { return }
        refreshPlan(grantID)
    }

    func canMoveFinding(_ finding: Finding, grantID: Int64) -> Bool {
        guard finding.action.isExecutable else { return false }
        guard let plan = plans[grantID] ?? (try? engine?.plan(grantID: grantID)) else { return false }
        return plan.preview.validity == .current
    }

    func moveConflictReason(grantID: Int64) -> String? {
        guard let plan = plans[grantID] ?? (try? engine?.plan(grantID: grantID)) else { return nil }
        guard plan.preview.validity == .outdated else { return nil }
        if let problem = plan.preview.problems.first {
            return problem.detail
        }
        return "The preview is outdated. Scan again before moving."
    }

    func moveFinding(_ finding: Finding, grantID: Int64) {
        guard let engine, canMoveFinding(finding, grantID: grantID) else { return }
        perform {
            let outcome = try engine.moveFinding(grantID: grantID, findingID: finding.id)
            mutationOutcomesByFindingID[finding.id] = outcome
            if let itemID = outcome.custodyItemId {
                mutationOutcomesByCustodyID[itemID] = outcome
            }
            view = try engine.view()
            refreshPlan(grantID)
            custodyItems = try engine.listCustody()
        }
    }

    func restoreCustody(itemID: Int64) {
        guard let engine else { return }
        perform {
            let outcome = try engine.restoreCustody(itemID: itemID)
            mutationOutcomesByCustodyID[itemID] = outcome
            if let findingID = outcome.findingId {
                mutationOutcomesByFindingID[findingID] = outcome
            }
            view = try engine.view()
            custodyItems = try engine.listCustody()
            if let selectedGrantID {
                refreshPlan(selectedGrantID)
            }
        }
    }

    func refreshCustody() {
        guard let engine else { return }
        perform {
            custodyItems = try engine.listCustody()
        }
    }

    func clearActivity() {
        guard let engine else { return }
        perform {
            view = try engine.clearActivity()
        }
    }

    func hintedDirectory(_ name: String) -> URL? {
        let url = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(name, isDirectory: true)
        var isDirectory = ObjCBool(false)
        guard FileManager.default.fileExists(atPath: url.path, isDirectory: &isDirectory), isDirectory.boolValue else {
            return nil
        }
        return url
    }

    private func acceptProgress(token: UUID, visited: UInt64) {
        guard activeScan == token else { return }
        phase = .scanning(visited: visited)
    }

    private func finishScan(token: UUID, grantID: Int64, result: Result<ScanResult, any Error>) {
        outstandingScanJobs = max(0, outstandingScanJobs - 1)
        let isCurrent = activeScan == token
        if isCurrent {
            activeScan = nil
            activeScanGrantID = nil
            phase = .idle
        }
        switch result {
        case .success(let scan):
            if scan.outcome.accepted {
                snapshots[grantID] = scan.outcome.snapshot
                refreshPlan(grantID)
            }
            if isCurrent {
                view = scan.view
            } else if let engine, let fresh = try? engine.view() {
                view = fresh
            }
            refreshOutdatedPlans()
        case .failure(let error):
            if isCurrent {
                requestError = (error as? CustosError)?.message ?? "The scan could not be completed."
            }
        }
    }

    private func refreshPlan(_ grantID: Int64) {
        guard let engine else { return }
        plans[grantID] = try? engine.plan(grantID: grantID)
    }

    private func refreshOutdatedPlans() {
        let granted = Set(grants.map(\.id))
        for (grantID, plan) in plans {
            if !granted.contains(grantID) {
                plans[grantID] = nil
            } else if plan.preview.previewRevision != view.previewRevision {
                refreshPlan(grantID)
            }
        }
    }

    private func perform(_ body: () throws -> Void) {
        do {
            try body()
            refreshOutdatedPlans()
            requestError = nil
        } catch let error as CustosError {
            requestError = error.message
        } catch {
            requestError = "The request could not be completed."
        }
    }
}
