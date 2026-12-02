import CustosBridge
import SwiftUI

struct CleanupPane: View {
    @Bindable var model: AppModel
    @State private var selection: Finding.ID?

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Cleanup preview")
                .font(.title2)
            Text(model.build?.planStatement ?? "No cleanup action is available. This preview does not change files.")
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
            if let grant = model.selectedGrant {
                let findings = model.plan(for: grant.id)?.findings ?? []
                let excluded = model.plan(for: grant.id)?.excludedCount ?? 0
                HStack {
                    Text(grant.path).lineLimit(1).truncationMode(.middle)
                    Spacer()
                    Text("\(findings.count) shown, \(excluded) excluded")
                        .foregroundStyle(.secondary)
                        .monospacedDigit()
                }
                Table(findings, selection: $selection) {
                    TableColumn("Resource") { finding in
                        Text(finding.displayPath).lineLimit(1).truncationMode(.middle)
                    }
                    TableColumn("State") { finding in
                        StateBadge(title: finding.state.title)
                    }
                    TableColumn("Items") { finding in
                        Text("\(finding.itemCount)").monospacedDigit()
                    }
                    TableColumn("Logical") { finding in
                        Text(ByteText.binary(finding.namedLogicalBytes)).monospacedDigit()
                    }
                    TableColumn("Action") { _ in
                        Text("Unavailable")
                    }
                }
                .frame(minHeight: 240)
                .accessibilityLabel("Findings")
                HStack {
                    Button("Exclude") {
                        guard let selection, let finding = findings.first(where: { $0.id == selection }) else { return }
                        model.exclude(finding: finding, grantID: grant.id)
                    }
                    .disabled(selection == nil)
                    Text("Excluded items stay on disk and remain in the storage totals.")
                        .foregroundStyle(.secondary)
                }
                if let selection, let finding = findings.first(where: { $0.id == selection }) {
                    GroupBox("Why this is listed") {
                        VStack(alignment: .leading, spacing: 8) {
                            ForEach(Array(finding.reasons.enumerated()), id: \.offset) { _, reason in
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(reason.code).font(.caption.monospaced())
                                    Text(reason.detail).fixedSize(horizontal: false, vertical: true)
                                }
                            }
                            Text(finding.action.explanation)
                            if finding.sharedLink {
                                Text("A name in this item has more than one link. Logical bytes here are by name, not unique identities.")
                            }
                            if !finding.allocationComplete {
                                Text("Allocated size was missing for at least one file in this item.")
                            }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
            } else {
                ContentUnavailableView("No folder granted", systemImage: "tray", description: Text("Choose a folder in Overview before reviewing cleanup."))
            }
            Spacer(minLength: 0)
        }
        .padding(20)
        .navigationTitle("Cleanup")
    }
}

struct AgentsPane: View {
    @Bindable var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("AI agents")
                    .font(.title2)
                Text("Discovery uses names and directory layout inside folders you grant. Granting a project does not grant an agent's global state folder. Contents of transcripts, history, and credentials are not read.")
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
                HStack {
                    if let claude = model.hintedDirectory(".claude") {
                        Button("Choose Claude State Folder") { model.chooseFolders(startingAt: claude) }
                    }
                    if let codex = model.hintedDirectory(".codex") {
                        Button("Choose Codex State Folder") { model.chooseFolders(startingAt: codex) }
                    }
                }
                if let snapshot = model.selectedSnapshot {
                    if snapshot.agents.isEmpty {
                        Text("No supported agent layout was found in the last scan of this folder.")
                            .foregroundStyle(.secondary)
                    }
                    ForEach(snapshot.agents) { agent in
                        agentCard(agent)
                    }
                } else {
                    Text("Scan a granted folder to look for Claude Code or Codex layouts.")
                        .foregroundStyle(.secondary)
                }
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .navigationTitle("AI Agents")
    }

    private func agentCard(_ agent: AgentReport) -> some View {
        GroupBox(agent.family == .claudeCode ? "Claude Code" : "Codex") {
            VStack(alignment: .leading, spacing: 6) {
                Text(layoutTitle(agent.layout) + " · " + agent.displayPath)
                Text("Version unknown")
                    .foregroundStyle(.secondary)
                Text(activityTitle(agent.activity))
                ForEach(agent.counts, id: \.label) { count in
                    Text("\(count.label): \(count.value)")
                        .monospacedDigit()
                }
                ForEach(Array(agent.evidence.enumerated()), id: \.offset) { _, reason in
                    Text(reason.detail).fixedSize(horizontal: false, vertical: true)
                }
                ForEach(agent.limitations, id: \.self) { limitation in
                    Text(limitation)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func layoutTitle(_ layout: AgentLayout) -> String {
        switch layout {
        case .stateHome: "State home"
        case .projectConfiguration: "Project configuration"
        case .scratchpad: "Scratchpad"
        }
    }

    private func activityTitle(_ activity: ActivityEvidence) -> String {
        switch activity {
        case .processNameObserved: "Activity: a matching process name was visible. The session was not identified."
        case .unknown: "Activity: unknown."
        case .visibilityUnavailable: "Activity: process names could not be read."
        }
    }
}

struct ActivityPane: View {
    var model: AppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Activity")
                .font(.title2)
            Text("Local notes about grants and scans. File contents are not included.")
                .foregroundStyle(.secondary)
            if model.activity.isEmpty {
                ContentUnavailableView("No activity yet", systemImage: "clock", description: Text("Grant a folder or run a scan."))
            } else {
                List(model.activity) { event in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(event.date, format: .dateTime)
                            .font(.headline)
                        if !event.rootPath.isEmpty {
                            Text(event.rootPath)
                                .lineLimit(1)
                                .truncationMode(.middle)
                                .textSelection(.enabled)
                        }
                        Text(event.summary)
                            .foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .padding(.vertical, 4)
                }
            }
            Spacer(minLength: 0)
        }
        .padding(20)
        .navigationTitle("Activity")
    }
}

struct SettingsPane: View {
    @Bindable var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("Settings")
                    .font(.title2)
                GroupBox("Granted folders") {
                    if model.grants.isEmpty {
                        Text("None.").foregroundStyle(.secondary)
                    }
                    ForEach(model.grants) { grant in
                        HStack {
                            Text(grant.path).lineLimit(1).truncationMode(.middle).textSelection(.enabled)
                            Spacer()
                            Button("Revoke") { model.revoke(id: grant.id) }
                                .accessibilityLabel("Revoke \(grant.path)")
                                .accessibilityInputLabels(["Revoke"])
                        }
                    }
                    Button("Choose Folder") { model.chooseFolders() }
                        .disabled(!model.isAvailable)
                }
                GroupBox("Exclusions") {
                    let rows = model.grants.flatMap { grant in
                        model.exclusions(for: grant.id).map { (grant.path, $0) }
                    }
                    if rows.isEmpty {
                        Text("None. Exclusions hide items from the cleanup preview only.")
                            .foregroundStyle(.secondary)
                    }
                    ForEach(rows, id: \.1.id) { row in
                        HStack {
                            VStack(alignment: .leading) {
                                Text(row.1.relativePath == "." ? "(granted folder)" : row.1.relativePath)
                                Text(row.0).font(.caption).foregroundStyle(.secondary).lineLimit(1).truncationMode(.middle)
                            }
                            Spacer()
                            Button("Remove") { model.removeExclusion(row.1) }
                                .accessibilityLabel("Remove exclusion \(row.1.relativePath == "." ? "(granted folder)" : row.1.relativePath) in \(row.0)")
                                .accessibilityInputLabels(["Remove"])
                        }
                    }
                }
                GroupBox("Capabilities on this Mac") {
                    VStack(alignment: .leading, spacing: 6) {
                        if model.capabilities.isEmpty {
                            Text("Capabilities could not be read.").foregroundStyle(.secondary)
                        }
                        ForEach(model.capabilities) { capability in
                            VStack(alignment: .leading, spacing: 2) {
                                Text("\(capability.name): \(capability.status == .available ? "Available" : "Unavailable")")
                                Text(capability.detail)
                                    .foregroundStyle(.secondary)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                GroupBox("About this build") {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Custos \(model.build?.productVersion ?? "unknown")")
                        Text("Rule set \(model.build?.ruleVersion ?? "unknown")")
                            .font(.body.monospaced())
                        Text("Shared core: Rust, interface version \(CustosEngine.abiVersion)")
                            .font(.body.monospaced())
                        Text("Core features work offline. There is no account and no network service in this build.")
                        Text("Cleanup execution, scheduling, and automatic deletion are off. They stay off until their safety checks pass.")
                        Text("Recovery of quarantined files is not available yet, because this build does not quarantine anything.")
                        Button("Clear Activity") { model.clearActivity() }
                            .disabled(!model.isAvailable)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .navigationTitle("Settings")
    }
}

struct StateBadge: View {
    var title: String

    var body: some View {
        Text(title)
            .font(.caption)
            .padding(.horizontal, 8)
            .padding(.vertical, 2)
            .background(.quaternary, in: Capsule())
            .accessibilityLabel(title)
    }
}
