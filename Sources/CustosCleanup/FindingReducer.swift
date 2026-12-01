import CustosCore

public struct FindingReducer: Sendable {
    private var findings: [String: Finding] = [:]
    private var owners: [String: FindingKind] = [:]
    public let rootPath: String

    public init(rootPath: String) {
        self.rootPath = rootPath
    }

    public mutating func observe(_ entry: CatalogEntry) {
        if let owner = owner(of: entry.relativePath) {
            let breaksOut = owner.kind.isProtectedOwner == false && isProtectedLeaf(entry)
            if !breaksOut {
                absorb(entry, into: owner.prefix)
                return
            }
        }
        guard let created = makeFinding(entry) else { return }
        findings[entry.relativePath] = created
        if entry.kind == .directory {
            owners[entry.relativePath] = created.kind
        }
    }

    public func snapshot() -> [Finding] {
        findings.values.sorted { left, right in
            if left.relativePath == right.relativePath { return left.kind.rawValue < right.kind.rawValue }
            return left.relativePath < right.relativePath
        }
    }

    private func isProtectedLeaf(_ entry: CatalogEntry) -> Bool {
        if NameRule.protectedDirectory(entry.name) != nil { return true }
        if NameRule.isCredential(entry.name) { return true }
        if entry.kind == .regular && NameRule.isDatabase(entry.name) { return true }
        return false
    }

    private func makeFinding(_ entry: CatalogEntry) -> Finding? {
        let kind: FindingKind
        let state: LifecycleState
        let reason: Reason
        if let protected = NameRule.protectedDirectory(entry.name), entry.kind == .directory {
            kind = protected
            state = .retained
            reason = directoryReason(protected)
        } else if NameRule.isCredential(entry.name) {
            kind = .credentialFile
            state = .retained
            reason = Reason(
                code: "protected.credential-name",
                detail: "The name matches a credential or environment file. Contents were not read. The item stays protected."
            )
        } else if entry.kind == .regular && NameRule.isDatabase(entry.name) {
            kind = .databaseFile
            state = .retained
            reason = Reason(
                code: "protected.database-name",
                detail: "The name matches a database file. Contents were not read. The item stays protected."
            )
        } else if entry.kind == .directory && NameRule.reviewDirectory(entry.name) != nil {
            kind = .packageOrBuildDirectory
            state = .reviewRequired
            reason = Reason(
                code: "review.package-or-build-directory",
                detail: "The directory name is a common package or build cache. That does not prove the contents are disposable, so Custos will not remove them."
            )
        } else if ScratchpadRule.matches(
            relativePath: entry.relativePath,
            rootPath: rootPath,
            name: entry.name,
            isDirectory: entry.kind == .directory
        ) {
            kind = .claudeScratchpad
            state = .retained
            reason = Reason(
                code: "protected.claude-scratchpad",
                detail: "The path matches Claude Code's documented session scratchpad. Scratchpads can hold drafts and are retained with the session. They are not disposable."
            )
        } else {
            return nil
        }
        if entry.kind != .directory && (kind == .sourceControlDirectory || kind == .claudeDirectory || kind == .codexDirectory || kind == .packageOrBuildDirectory || kind == .claudeScratchpad) {
            return nil
        }
        return newFinding(entry, kind: kind, state: state, reason: reason)
    }

    private func directoryReason(_ kind: FindingKind) -> Reason {
        switch kind {
        case .sourceControlDirectory:
            Reason(
                code: "protected.source-control",
                detail: "Source-control metadata stays in place. A clean or merged checkout is not evidence that the directory is disposable."
            )
        case .claudeDirectory:
            Reason(
                code: "protected.claude-state",
                detail: "This is Claude configuration or local state. Transcripts, memory, checkpoints, and settings stay protected. Contents were not read."
            )
        case .codexDirectory:
            Reason(
                code: "protected.codex-state",
                detail: "This is Codex configuration or local state. History and credentials stay protected. Contents were not read."
            )
        default:
            Reason(code: "protected.directory", detail: "This directory stays protected.")
        }
    }

    private func newFinding(_ entry: CatalogEntry, kind: FindingKind, state: LifecycleState, reason: Reason) -> Finding {
        var finding = Finding(
            id: "\(kind.rawValue)|\(entry.identity.device)|\(entry.identity.inode)|\(entry.relativePath)",
            relativePath: entry.relativePath,
            kind: kind,
            state: state,
            reasons: [reason],
            itemCount: 1,
            namedLogicalBytes: entry.kind == .regular ? entry.logicalBytes : 0,
            namedAllocatedBytes: entry.kind == .regular ? (entry.allocatedBytes ?? 0) : 0,
            allocationComplete: entry.kind != .regular || entry.allocatedBytes != nil,
            sharedLink: entry.kind == .regular && entry.linkCount > 1,
            action: .unavailable(
                Reason(
                    code: "action.unavailable.mutation-not-qualified",
                    detail: "Custos cannot move, quarantine, or delete this item. Safe mutation and recovery have not been qualified."
                )
            ),
            identity: entry.identity,
            ruleVersion: CustosContract.ruleVersion
        )
        if entry.kind == .regular && entry.allocatedBytes == nil {
            finding.allocationComplete = false
        }
        return finding
    }

    private mutating func absorb(_ entry: CatalogEntry, into prefix: String) {
        guard var finding = findings[prefix] else { return }
        finding.itemCount += 1
        if entry.kind == .regular {
            finding.namedLogicalBytes += entry.logicalBytes
            if let allocated = entry.allocatedBytes {
                finding.namedAllocatedBytes += allocated
            } else {
                finding.allocationComplete = false
            }
            if entry.linkCount > 1 {
                finding.sharedLink = true
            }
        }
        findings[prefix] = finding
    }

    private func owner(of path: String) -> (prefix: String, kind: FindingKind)? {
        var best: (prefix: String, kind: FindingKind)?
        for (prefix, kind) in owners {
            guard PathScope.covers(path: path, prefix: prefix) else { continue }
            if best == nil || prefix.count > best!.prefix.count {
                best = (prefix, kind)
            }
        }
        return best
    }
}
