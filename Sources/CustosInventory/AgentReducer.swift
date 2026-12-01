import CustosCore

public struct AgentReducer: Sendable {
    private var claude: [String: ClaudeBucket] = [:]
    private var codex: [String: CodexBucket] = [:]
    private var scratchpads: [String: FileIdentity] = [:]
    private let rootName: String

    public init(rootName: String) {
        self.rootName = rootName
        if rootName.lowercased() == ".claude" {
            claude[""] = ClaudeBucket()
        }
        if rootName.lowercased() == ".codex" {
            codex[""] = CodexBucket()
        }
    }

    public mutating func observe(_ entry: CatalogEntry) {
        if entry.kind == .directory && entry.name.lowercased() == ".claude" {
            claude[entry.relativePath] = claude[entry.relativePath] ?? ClaudeBucket()
        }
        if entry.kind == .directory && entry.name.lowercased() == ".codex" {
            codex[entry.relativePath] = codex[entry.relativePath] ?? CodexBucket()
        }
        if entry.kind == .directory && entry.name.lowercased() == "scratchpad" {
            scratchpads[entry.relativePath] = entry.identity
        }
        for prefix in claude.keys {
            guard let relative = relative(to: prefix, path: entry.relativePath) else { continue }
            recordClaude(relative, entry: entry, prefix: prefix)
        }
        for prefix in codex.keys {
            guard let relative = relative(to: prefix, path: entry.relativePath) else { continue }
            recordCodex(relative, entry: entry, prefix: prefix)
        }
    }

    public func reports(rootPath: String, processes: ProcessObservation) -> [AgentReport] {
        var reports: [AgentReport] = []
        for prefix in claude.keys.sorted() {
            guard let bucket = claude[prefix] else { continue }
            let layout: AgentLayout = (bucket.hasProjects || bucket.hasHistory || bucket.hasCredentials) ? .stateHome : .projectConfiguration
            reports.append(claudeReport(prefix: prefix, bucket: bucket, layout: layout, processes: processes))
        }
        for prefix in codex.keys.sorted() {
            guard let bucket = codex[prefix] else { continue }
            let layout: AgentLayout = (bucket.hasAuth || bucket.hasHistory || bucket.sawSessions || bucket.sawArchived) ? .stateHome : .projectConfiguration
            reports.append(codexReport(prefix: prefix, bucket: bucket, layout: layout, processes: processes))
        }
        for path in scratchpads.keys.sorted() {
            let name = path.split(separator: "/").last.map(String.init) ?? rootName
            guard ScratchpadRule.matches(relativePath: path, rootPath: rootPath, name: name, isDirectory: true) else { continue }
            reports.append(scratchpadReport(path: path, processes: processes))
        }
        return reports.sorted { left, right in
            if left.family.rawValue == right.family.rawValue { return left.relativePath < right.relativePath }
            return left.family.rawValue < right.family.rawValue
        }
    }

    private mutating func recordClaude(_ relative: String, entry: CatalogEntry, prefix: String) {
        guard var bucket = claude[prefix] else { return }
        let parts = relative.split(separator: "/").map(String.init)
        if parts.count == 1 && entry.kind != .directory {
            switch entry.name.lowercased() {
            case "settings.json", "settings.local.json": bucket.hasSettings = true
            case "history.jsonl": bucket.hasHistory = true
            case ".credentials.json": bucket.hasCredentials = true
            default: break
            }
        }
        if parts.count == 1 && entry.kind == .directory && entry.name == "projects" {
            bucket.hasProjects = true
        }
        if parts.count == 2 && parts[0] == "projects" && entry.kind == .directory {
            bucket.projectDirectories += 1
        }
        if parts.count == 3 && parts[0] == "projects" && entry.name.lowercased().hasSuffix(".jsonl") && entry.kind == .regular {
            if entry.name.contains(".orphaned") || entry.name.contains(".superseded") {
                bucket.superseded += 1
            } else {
                bucket.transcripts += 1
            }
        }
        if parts.count == 2 && parts[0] == "file-history" && entry.kind == .directory {
            bucket.checkpoints += 1
        }
        if parts.count == 3 && parts[0] == "projects" && entry.name == "memory" && entry.kind == .directory {
            bucket.memoryDirectories += 1
        }
        claude[prefix] = bucket
    }

    private mutating func recordCodex(_ relative: String, entry: CatalogEntry, prefix: String) {
        guard var bucket = codex[prefix] else { return }
        let parts = relative.split(separator: "/").map(String.init)
        if parts.count == 1 && entry.kind != .directory {
            switch entry.name.lowercased() {
            case "config.toml": bucket.hasConfig = true
            case "auth.json": bucket.hasAuth = true
            case "history.jsonl": bucket.hasHistory = true
            default: break
            }
        }
        if parts.count == 1 && entry.kind == .directory && entry.name == "sessions" {
            bucket.sawSessions = true
        }
        if parts.count == 1 && entry.kind == .directory && entry.name == "archived_sessions" {
            bucket.sawArchived = true
        }
        if entry.kind == .regular && entry.name.lowercased().hasSuffix(".jsonl") {
            if parts.first == "sessions" {
                bucket.sessionJSONL += 1
            } else if parts.first == "archived_sessions" {
                bucket.archivedJSONL += 1
            }
        }
        codex[prefix] = bucket
    }

    private func claudeReport(prefix: String, bucket: ClaudeBucket, layout: AgentLayout, processes: ProcessObservation) -> AgentReport {
        var evidence = [
            Reason(
                code: "agent.claude.layout",
                detail: layout == .stateHome
                    ? "The folder matches Claude Code local state. File contents were not read. The tool version was not established."
                    : "The folder matches Claude Code project configuration. It is not treated as the global session store. Contents were not read."
            )
        ]
        if bucket.hasSettings { evidence.append(Reason(code: "agent.claude.settings-present", detail: "A settings file is present. It was not opened.")) }
        if bucket.hasHistory { evidence.append(Reason(code: "agent.claude.history-present", detail: "history.jsonl is present. It was not opened.")) }
        if bucket.hasCredentials { evidence.append(Reason(code: "agent.claude.credentials-present", detail: "A credentials file is present. It was not opened.")) }
        var limitations = [
            "Claude Code's own retention sweep is authoritative for files it manages. Custos does not replace it.",
        ]
        let activity = activity(observed: processes.claudeNameObserved, failed: processes.failed, limitations: &limitations)
        if activity == .unknown {
            limitations.append("No process named claude was visible. That does not show these files are unused.")
        }
        return AgentReport(
            id: "claude|\(prefix)",
            family: .claudeCode,
            layout: layout,
            relativePath: prefix,
            version: nil,
            activity: activity,
            counts: [
                AgentCount(label: "Project directories", value: bucket.projectDirectories),
                AgentCount(label: "Transcript files", value: bucket.transcripts),
                AgentCount(label: "Superseded transcript files", value: bucket.superseded),
                AgentCount(label: "Checkpoint directories", value: bucket.checkpoints),
                AgentCount(label: "Memory directories", value: bucket.memoryDirectories),
            ],
            limitations: limitations,
            evidence: evidence
        )
    }

    private func codexReport(prefix: String, bucket: CodexBucket, layout: AgentLayout, processes: ProcessObservation) -> AgentReport {
        var evidence = [
            Reason(
                code: "agent.codex.layout",
                detail: layout == .stateHome
                    ? "The folder matches a Codex home (CODEX_HOME, normally ~/.codex). config.toml, auth.json, and history.jsonl were identified by name and not opened."
                    : "The folder matches Codex project configuration. It is not treated as the user state home. Contents were not read."
            )
        ]
        if bucket.sawSessions || bucket.sawArchived {
            evidence.append(
                Reason(
                    code: "agent.codex.session-directory-unconfirmed",
                    detail: "A sessions or archived_sessions directory is present. The current Codex config reference does not document that layout. Names were counted and contents were not read."
                )
            )
        }
        var limitations = [
            "Codex session ownership is not established from a directory listing. Archived, resumed, and forked threads are not distinguished.",
        ]
        let activity = activity(observed: processes.codexNameObserved, failed: processes.failed, limitations: &limitations)
        if activity == .unknown {
            limitations.append("No process named codex was visible. That does not show these files are unused.")
        }
        return AgentReport(
            id: "codex|\(prefix)",
            family: .codex,
            layout: layout,
            relativePath: prefix,
            version: nil,
            activity: activity,
            counts: [
                AgentCount(label: "JSONL files under sessions", value: bucket.sessionJSONL),
                AgentCount(label: "JSONL files under archived_sessions", value: bucket.archivedJSONL),
            ],
            limitations: limitations,
            evidence: evidence
        )
    }

    private func scratchpadReport(path: String, processes: ProcessObservation) -> AgentReport {
        var limitations = [
            "A matching path can still hold the only copy of a draft. The operating system may also delete temp files on its own.",
        ]
        let activity = activity(observed: processes.claudeNameObserved, failed: processes.failed, limitations: &limitations)
        return AgentReport(
            id: "scratchpad|\(path)",
            family: .claudeCode,
            layout: .scratchpad,
            relativePath: path,
            version: nil,
            activity: activity,
            counts: [],
            limitations: limitations,
            evidence: [
                Reason(
                    code: "agent.claude.scratchpad-path",
                    detail: "The path matches the documented macOS scratchpad shape under a claude-<user id> temp directory. Contents were not read and are not disposable."
                )
            ]
        )
    }

    private func activity(observed: Bool, failed: Bool, limitations: inout [String]) -> ActivityEvidence {
        if failed {
            limitations.append("Process names could not be read. Activity is unknown.")
            return .visibilityUnavailable
        }
        if observed { return .processNameObserved }
        return .unknown
    }

    private func relative(to prefix: String, path: String) -> String? {
        if prefix.isEmpty { return path.isEmpty ? nil : path }
        guard path.hasPrefix(prefix + "/") else { return nil }
        return String(path.dropFirst(prefix.count + 1))
    }
}

private struct ClaudeBucket: Sendable {
    var projectDirectories = 0
    var transcripts = 0
    var superseded = 0
    var checkpoints = 0
    var memoryDirectories = 0
    var hasSettings = false
    var hasHistory = false
    var hasCredentials = false
    var hasProjects = false
}

private struct CodexBucket: Sendable {
    var hasConfig = false
    var hasAuth = false
    var hasHistory = false
    var sawSessions = false
    var sawArchived = false
    var sessionJSONL = 0
    var archivedJSONL = 0
}
