import AppKit
import CustosCleanup
import CustosCore
import CustosSession
import Foundation
import Observation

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
        case .cleanup: "tray"
        case .agents: "cpu"
        case .activity: "clock"
        case .settings: "gearshape"
        }
    }
}

enum ScanPhase: Equatable {
    case idle
    case scanning(visited: Int)
    case failed(String)
}

@MainActor
@Observable
final class AppModel {
    var section: AppSection = .overview
    var phase: ScanPhase = .idle
    var blockingError: String?
    var selectedGrantID: UUID?
    var snapshots: [UUID: ScanSnapshot] = [:]

    private let store: GrantStore?
    private var persisted: PersistedState
    private var canPersist: Bool
    private let scanner = SessionScanner()
    private var scanTask: Task<Void, Never>?
    private var generations: [UUID: Int] = [:]
    let host: HostFacts

    init(store: GrantStore?) {
        self.store = store
        self.host = LocalMachine.current()
        guard let store else {
            persisted = .empty
            canPersist = false
            blockingError = "Custos could not open its local settings folder. Scanning still works until you quit, and nothing will be saved."
            return
        }
        switch store.load() {
        case .missing:
            persisted = .empty
            canPersist = true
        case .ready(let state):
            persisted = state
            canPersist = true
            selectedGrantID = state.grants.first?.id
        case .unreadable(let message):
            persisted = .empty
            canPersist = false
            blockingError = message + " Existing settings were left unchanged."
        case .unsupportedSchema(let version):
            persisted = .empty
            canPersist = false
            blockingError = "Settings were written with schema \(version), which this version does not understand. They were left unchanged."
        }
    }

    var grants: [Grant] { persisted.grants }
    var activity: [ActivityEvent] { persisted.activity.reversed() }

    var selectedGrant: Grant? {
        grants.first { $0.id == selectedGrantID }
    }

    var selectedSnapshot: ScanSnapshot? {
        guard let selectedGrantID else { return nil }
        return snapshots[selectedGrantID]
    }

    func plan(for snapshot: ScanSnapshot?, grantID: UUID?) -> CleanupPlan {
        let excluded = persisted.exclusions
            .filter { $0.grantID == grantID }
            .map(\.relativePath)
        return CleanupPlanFactory.make(findings: snapshot?.findings ?? [], excludedPaths: excluded)
    }

    func exclusions(for grantID: UUID) -> [Exclusion] {
        persisted.exclusions.filter { $0.grantID == grantID }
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
        let cleaned = URL(fileURLWithPath: path).standardizedFileURL.path
        if let existing = persisted.grants.first(where: { $0.path == cleaned }) {
            selectedGrantID = existing.id
            return
        }
        let grant = Grant(id: UUID(), path: cleaned, createdAt: Date())
        persisted.grants.append(grant)
        selectedGrantID = grant.id
        record(kind: "grantAdded", rootPath: cleaned, summary: "Granted a folder for metadata scanning.")
        persist()
    }

    func revoke(id: UUID) {
        generations[id, default: 0] += 1
        scanTask?.cancel()
        phase = .idle
        snapshots[id] = nil
        guard let grant = persisted.grants.first(where: { $0.id == id }) else { return }
        persisted.grants.removeAll { $0.id == id }
        persisted.exclusions.removeAll { $0.grantID == id }
        if selectedGrantID == id {
            selectedGrantID = persisted.grants.first?.id
        }
        record(kind: "grantRevoked", rootPath: grant.path, summary: "Revoked a folder. Its scan results were dropped.")
        persist()
    }

    func scanSelected() {
        guard let grant = selectedGrant else { return }
        generations[grant.id, default: 0] += 1
        let generation = generations[grant.id] ?? 0
        let path = grant.path
        let grantID = grant.id
        phase = .scanning(visited: 0)
        let scanner = self.scanner
        scanTask = Task.detached(priority: .userInitiated) {
            let snapshot = await scanner.scan(rootPath: path, onProgress: { progress in
                NotificationCenter.default.post(
                    name: .custosScanProgress,
                    object: ScanEvent(grantID: grantID, generation: generation, visited: progress.visitedEntries, snapshot: nil)
                )
            })
            NotificationCenter.default.post(
                name: .custosScanFinished,
                object: ScanEvent(grantID: grantID, generation: generation, visited: snapshot.visitedEntries, snapshot: snapshot)
            )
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

    func acceptProgress(grantID: UUID, generation: Int, visited: Int) {
        guard generations[grantID] == generation else { return }
        phase = .scanning(visited: visited)
    }

    func acceptSnapshot(grantID: UUID, generation: Int, snapshot: ScanSnapshot) {
        guard generations[grantID] == generation, grants.contains(where: { $0.id == grantID }) else { return }
        snapshots[grantID] = snapshot
        phase = .idle
        let summary: String
        let kind: String
        if snapshot.gaps.contains(.cancelled) {
            kind = "scanCancelled"
            summary = "Scan cancelled. Visited \(snapshot.visitedEntries) entries. Result is partial."
        } else if snapshot.isComplete {
            kind = "scanFinished"
            summary = "Scan finished. Visited \(snapshot.visitedEntries) entries. Protected or review findings: \(snapshot.findings.count)."
        } else {
            kind = "scanFinished"
            summary = "Scan finished with partial coverage. Visited \(snapshot.visitedEntries) entries. Findings: \(snapshot.findings.count)."
        }
        record(kind: kind, rootPath: snapshot.rootPath, summary: summary)
        persist()
    }

    func cancelScan() {
        guard let id = selectedGrantID else { return }
        generations[id, default: 0] += 1
        scanTask?.cancel()
        phase = .idle
        record(kind: "scanCancelled", rootPath: selectedGrant?.path ?? "", summary: "Scan cancelled before a new result was kept.")
        persist()
    }

    func exclude(finding: Finding, grantID: UUID) {
        let stored = finding.relativePath.isEmpty ? "." : finding.relativePath
        guard !persisted.exclusions.contains(where: { $0.grantID == grantID && $0.relativePath == stored }) else { return }
        persisted.exclusions.append(Exclusion(id: UUID(), grantID: grantID, relativePath: stored))
        persist()
    }

    func removeExclusion(id: UUID) {
        persisted.exclusions.removeAll { $0.id == id }
        persist()
    }

    func clearActivity() {
        persisted.activity = []
        persist()
    }

    private func record(kind: String, rootPath: String, summary: String) {
        let event = ActivityEvent(id: UUID(), at: Date(), kind: kind, rootPath: rootPath, summary: summary)
        persisted.activity = ActivityLog.appended(persisted.activity, event)
    }

    private func persist() {
        guard canPersist, let store else { return }
        do {
            try store.save(persisted)
        } catch {
            canPersist = false
            blockingError = "Custos could not save settings and left the previous file unchanged."
        }
    }
}

extension Notification.Name {
    static let custosScanProgress = Notification.Name("custos.scan.progress")
    static let custosScanFinished = Notification.Name("custos.scan.finished")
}

final class ScanEvent: NSObject {
    let grantID: UUID
    let generation: Int
    let visited: Int
    let snapshot: ScanSnapshot?

    init(grantID: UUID, generation: Int, visited: Int, snapshot: ScanSnapshot?) {
        self.grantID = grantID
        self.generation = generation
        self.visited = visited
        self.snapshot = snapshot
    }
}
