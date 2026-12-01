import CustosCleanup
import CustosCore
import CustosInventory
import CustosPlatformMac
import Foundation
import Synchronization

public struct ScanSnapshot: Sendable, Equatable {
    public var rootPath: String
    public var scannedAt: Date
    public var totals: StorageTotals
    public var findings: [Finding]
    public var agents: [AgentReport]
    public var gaps: [CoverageGap]
    public var notes: [CoverageNote]
    public var visitedEntries: Int
    public var peakDirectoryWorkers: Int
    public var ruleVersion: String
    public var volume: VolumeReading
    public var host: HostFacts

    public var isComplete: Bool { gaps.isEmpty }

    public init(
        rootPath: String,
        scannedAt: Date,
        totals: StorageTotals,
        findings: [Finding],
        agents: [AgentReport],
        gaps: [CoverageGap],
        notes: [CoverageNote],
        visitedEntries: Int,
        peakDirectoryWorkers: Int,
        ruleVersion: String,
        volume: VolumeReading,
        host: HostFacts
    ) {
        self.rootPath = rootPath
        self.scannedAt = scannedAt
        self.totals = totals
        self.findings = findings
        self.agents = agents
        self.gaps = gaps
        self.notes = notes
        self.visitedEntries = visitedEntries
        self.peakDirectoryWorkers = peakDirectoryWorkers
        self.ruleVersion = ruleVersion
        self.volume = volume
        self.host = host
    }

    public func textualSummary() -> String {
        var lines: [String] = [rootPath, ruleVersion]
        lines.append(contentsOf: gaps.map(\.explanation))
        lines.append(contentsOf: notes.map(\.explanation))
        for finding in findings {
            lines.append(finding.displayPath)
            lines.append(finding.kind.rawValue)
            lines.append(finding.state.rawValue)
            lines.append(contentsOf: finding.reasons.map { $0.code + " " + $0.detail })
            lines.append(finding.action.explanation)
        }
        for agent in agents {
            lines.append(agent.displayPath)
            lines.append(agent.family.rawValue)
            lines.append(agent.layout.rawValue)
            lines.append(agent.activity.rawValue)
            lines.append(contentsOf: agent.evidence.map { $0.code + " " + $0.detail })
            lines.append(contentsOf: agent.limitations)
            lines.append(contentsOf: agent.counts.map { "\($0.label) \($0.value)" })
        }
        return lines.joined(separator: "\n")
    }
}

public enum LocalMachine {
    public static func current() -> HostFacts { HostProbe.current() }
}

struct WorkerGate: Sendable {
    var current = 0
    var peak = 0
}

public struct SessionScanner: Sendable {
    private let lister = DirectoryLister()

    public init() {}

    public func scan(
        rootPath: String,
        budget: ScanBudget = .readOnlyDefault,
        hooks: ScanHooks = .none,
        shouldStop: @escaping @Sendable () -> Bool = { false },
        onProgress: @escaping @Sendable (ScanProgress) -> Void = { _ in }
    ) async -> ScanSnapshot {
        let host = HostProbe.current()
        let volume = VolumeProbe.read(path: rootPath)
        switch lister.prepareRoot(path: rootPath) {
        case .failed(let gap):
            return ScanSnapshot(
                rootPath: rootPath,
                scannedAt: Date(),
                totals: StorageTotals(),
                findings: [],
                agents: [],
                gaps: [gap],
                notes: [],
                visitedEntries: 0,
                peakDirectoryWorkers: 0,
                ruleVersion: CustosContract.ruleVersion,
                volume: volume,
                host: host
            )
        case .ready(let job, let entry, let notes):
            let box = Mutex<ScanSnapshot?>(nil)
            let gate = Mutex(WorkerGate())
            await withTaskGroup(of: DirectoryPage.self) { group in
                var totals = StorageTotals()
                var findingReducer = FindingReducer(rootPath: job.path)
                var agentReducer = AgentReducer(rootName: entry.name)
                var gaps: [CoverageGap] = []
                var pending: [DirectoryJob] = []
                var inFlight = 0
                var visited = 0
                var halt = false
                var listedDirectories: Set<FileIdentity> = [job.identity]

                func note(_ gap: CoverageGap) {
                    if !gaps.contains(gap) { gaps.append(gap) }
                }
                func observe(_ entry: CatalogEntry) {
                    totals.include(entry)
                    findingReducer.observe(entry)
                    agentReducer.observe(entry)
                    visited += 1
                    if visited % 500 == 0 {
                        onProgress(ScanProgress(visitedEntries: visited))
                    }
                }
                observe(entry)
                if shouldStop() || Task.isCancelled {
                    note(.cancelled)
                    halt = true
                } else {
                    pending.append(job)
                }

                func pump() {
                    while inFlight < budget.maxDirectoryWorkers, !pending.isEmpty, !halt {
                        if shouldStop() || Task.isCancelled {
                            note(.cancelled)
                            halt = true
                            pending.removeAll()
                            return
                        }
                        let next = pending.removeFirst()
                        if next.depth > budget.maxDepth {
                            note(.depthBudget)
                            continue
                        }
                        inFlight += 1
                        let lister = self.lister
                        let hooks = hooks
                        group.addTask {
                            gate.withLock { state in
                                state.current += 1
                                if state.current > state.peak { state.peak = state.current }
                            }
                            defer {
                                gate.withLock { $0.current -= 1 }
                            }
                            hooks.beforeList()
                            defer { hooks.afterList() }
                            return lister.list(job: next)
                        }
                    }
                }

                pump()
                while inFlight > 0 {
                    guard let page = await group.next() else { break }
                    inFlight -= 1
                    if shouldStop() || Task.isCancelled {
                        note(.cancelled)
                        halt = true
                        pending.removeAll()
                    }
                    for gap in page.gaps { note(gap) }
                    var index = page.entries.startIndex
                    while index < page.entries.endIndex {
                        if halt { break }
                        let child = page.entries[index]
                        index = page.entries.index(after: index)
                        if child.depth > budget.maxDepth {
                            note(.depthBudget)
                            continue
                        }
                        if visited >= budget.maxEntries {
                            note(.entryBudget)
                            halt = true
                            pending.removeAll()
                            break
                        }
                        observe(child)
                    }
                    if !halt {
                        for child in page.descent {
                            if listedDirectories.contains(child.identity) { continue }
                            if child.depth > budget.maxDepth {
                                note(.depthBudget)
                                continue
                            }
                            listedDirectories.insert(child.identity)
                            pending.append(child)
                        }
                    }
                    pump()
                }
                onProgress(ScanProgress(visitedEntries: visited))
                let processes = ProcessNameProbe.relevantNames()
                var findings = findingReducer.snapshot()
                applyActivity(processes, to: &findings)
                let agents = agentReducer.reports(rootPath: job.path, processes: processes)
                let peak = gate.withLock { $0.peak }
                box.withLock {
                    $0 = ScanSnapshot(
                        rootPath: rootPath,
                        scannedAt: Date(),
                        totals: totals,
                        findings: findings,
                        agents: agents,
                        gaps: gaps,
                        notes: notes,
                        visitedEntries: visited,
                        peakDirectoryWorkers: peak,
                        ruleVersion: CustosContract.ruleVersion,
                        volume: VolumeProbe.read(path: job.path),
                        host: host
                    )
                }
            }
            return box.withLock { $0 } ?? emptyFailure(rootPath: rootPath, host: host, volume: volume)
        }
    }

    private func applyActivity(_ processes: ProcessObservation, to findings: inout [Finding]) {
        let reason = Reason(
            code: "activity.process-name-observed",
            detail: "A process with this agent's executable name was visible. The session that owns any particular file was not established, so the file stays protected."
        )
        for index in findings.indices {
            let claude = findings[index].kind.isClaude && processes.claudeNameObserved
            let codex = findings[index].kind.isCodex && processes.codexNameObserved
            if claude || codex {
                findings[index].state = .activeHold
                findings[index].reasons.append(reason)
            }
        }
    }

    private func emptyFailure(rootPath: String, host: HostFacts, volume: VolumeReading) -> ScanSnapshot {
        ScanSnapshot(
            rootPath: rootPath,
            scannedAt: Date(),
            totals: StorageTotals(),
            findings: [],
            agents: [],
            gaps: [.listingFailed(path: "", code: 0)],
            notes: [],
            visitedEntries: 0,
            peakDirectoryWorkers: 0,
            ruleVersion: CustosContract.ruleVersion,
            volume: volume,
            host: host
        )
    }
}
