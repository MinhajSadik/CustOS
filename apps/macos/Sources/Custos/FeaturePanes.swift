import CustosBridge
import SwiftUI

struct CleanupPane: View {
    @Bindable var model: AppModel
    @State private var selection: Finding.ID?
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        Group {
            if let grant = model.selectedGrant, let plan = model.plan(for: grant.id), !plan.findings.isEmpty {
                findingsWorkspace(grant: grant, plan: plan)
            } else {
                ScrollView {
                    shellContent
                        .padding(20)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
        .animation(reduceMotion ? nil : .easeInOut(duration: 0.12), value: selection)
        .navigationTitle("Cleanup")
        .onAppear {
            if let grantID = model.selectedGrantID { model.recheckPreview(grantID) }
        }
        .onChange(of: model.selectedGrantID) { _, grantID in
            selection = nil
            if let grantID { model.recheckPreview(grantID) }
        }
    }

    private var shellContent: some View {
        VStack(alignment: .leading, spacing: 16) {
            paneIntro
            CustodySteps()
            if let grant = model.selectedGrant {
                let plan = model.plan(for: grant.id)
                grantBand(grant: grant, plan: plan)
                if let conflict = model.moveConflictReason(grantID: grant.id) {
                    conflictLabel(conflict)
                }
                FindingsPlaceholder()
                SoftEmptyCopy(text: "No eligible items in the current preview. Scan from Overview when you want a fresh reading, or adjust exclusions in Settings.")
            } else {
                FindingsPlaceholder()
                SoftEmptyCopy(text: "Choose a folder in Overview to review cleanup. Until then, custody stays explained above so this pane is never an empty tray.")
                Button("Open Overview") { model.section = .overview }
                    .buttonStyle(.borderedProminent)
                    .tint(Palette.accent)
            }
        }
    }

    private var paneIntro: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text("Cleanup preview")
                .font(.title2)
                .foregroundStyle(Palette.text)
            Text(model.build?.planStatement ?? "Go build-cache trim entries can be moved into recoverable custody. Purge is not available.")
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private func grantBand(grant: Grant, plan: CleanupPlan?) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .firstTextBaseline) {
                Text(grant.path)
                    .font(Typeface.figures(.callout))
                    .lineLimit(1)
                    .truncationMode(.middle)
                    .textSelection(.enabled)
                Spacer()
                Text("\(plan?.findings.count ?? 0) shown, \(plan?.excludedByPath ?? 0) excluded by item, \(plan?.excludedByClass ?? 0) by class")
                    .foregroundStyle(Palette.textSecondary)
                    .monospacedDigit()
            }
            if let preview = plan?.preview {
                PreviewStatusView(preview: preview) { model.recheckPreview(grant.id) }
            }
        }
    }

    private func conflictLabel(_ conflict: String) -> some View {
        Label {
            Text(conflict).fixedSize(horizontal: false, vertical: true)
        } icon: {
            Image(systemName: "exclamationmark.triangle")
        }
        .font(.callout)
        .foregroundStyle(Palette.caution)
        .accessibilityLabel("Move blocked: \(conflict)")
    }

    private func findingsWorkspace(grant: Grant, plan: CleanupPlan) -> some View {
        let findings = plan.findings
        let selectedFinding = selection.flatMap { id in findings.first { $0.id == id } }
        return VStack(alignment: .leading, spacing: 12) {
            paneIntro
            grantBand(grant: grant, plan: plan)
            if let conflict = model.moveConflictReason(grantID: grant.id) {
                conflictLabel(conflict)
            }
            Table(findings, selection: $selection) {
                TableColumn("Resource") { finding in
                    Text(finding.displayPath)
                        .font(Typeface.figures(.body))
                        .lineLimit(1)
                        .truncationMode(.middle)
                }
                TableColumn("State") { finding in
                    StateBadge(finding.state.style)
                }
                TableColumn("Items") { finding in
                    Text("\(finding.itemCount)")
                        .monospacedDigit()
                        .frame(maxWidth: .infinity, alignment: .trailing)
                }
                TableColumn("Logical") { finding in
                    Text(ByteText.binary(finding.namedLogicalBytes))
                        .monospacedDigit()
                        .frame(maxWidth: .infinity, alignment: .trailing)
                }
                TableColumn("Action") { finding in
                    actionCell(finding, grantID: grant.id)
                }
                .width(min: 160, ideal: 220)
            }
            .frame(minHeight: 240)
            .animation(reduceMotion ? nil : .easeInOut(duration: 0.16), value: findings)
            .accessibilityLabel("Findings")
            actionBar(grantID: grant.id, selectedFinding: selectedFinding)
            if let finding = selectedFinding {
                selectedDetail(finding)
                    .transition(.opacity)
            }
            Spacer(minLength: 0)
        }
        .padding(20)
    }

    @ViewBuilder
    private func actionBar(grantID: Int64, selectedFinding: Finding?) -> some View {
        HStack(spacing: 10) {
            Button("Move") {
                guard let selectedFinding else { return }
                move(selectedFinding, grantID: grantID)
            }
            .buttonStyle(.borderedProminent)
            .tint(Palette.accent)
            .disabled(selectedFinding.map { !model.canMoveFinding($0, grantID: grantID) } ?? true)
            .accessibilityHint("Moves the selected disposable entry into recoverable custody on the same volume. The preview does not authorize the move by itself.")
            Button("Exclude") {
                guard let selectedFinding else { return }
                model.exclude(finding: selectedFinding, grantID: grantID)
            }
            .disabled(selectedFinding == nil)
            Menu("Exclude Class") {
                if let selectedFinding {
                    Button("\(selectedFinding.kind.classTitle) in This Folder") {
                        model.excludeClass(selectedFinding.kind, grantID: grantID, allFolders: false)
                    }
                    Button("\(selectedFinding.kind.classTitle) in All Folders") {
                        model.excludeClass(selectedFinding.kind, grantID: grantID, allFolders: true)
                    }
                }
            }
            .fixedSize()
            .disabled(selectedFinding == nil)
            .accessibilityHint("Hides every finding of the selected item's class from this preview. Protection rules still apply.")
            Text("Excluded items stay on disk and remain in the storage totals. Protection rules still apply.")
                .font(.callout)
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private func selectedDetail(_ finding: Finding) -> some View {
        GroupBox("Why this is listed") {
            VStack(alignment: .leading, spacing: 8) {
                ForEach(Array(finding.reasons.enumerated()), id: \.offset) { _, reason in
                    VStack(alignment: .leading, spacing: 2) {
                        Text(reason.code).font(.caption.monospaced()).foregroundStyle(Palette.textSecondary)
                        Text(reason.detail).fixedSize(horizontal: false, vertical: true)
                    }
                }
                Text(finding.action.explanation)
                if let outcome = model.mutationOutcomesByFindingID[finding.id] {
                    Label {
                        Text(outcome.detail).fixedSize(horizontal: false, vertical: true)
                    } icon: {
                        Image(systemName: outcome.status.style.symbol)
                    }
                    .foregroundStyle(outcome.status.style.tint)
                    .accessibilityLabel(outcome.summary)
                }
                if finding.sharedLink {
                    Text("A name in this item has more than one link. Logical bytes here are by name, not unique identities.")
                        .foregroundStyle(Palette.textSecondary)
                }
                if !finding.allocationComplete {
                    Text("Allocated size was missing for at least one file in this item.")
                        .foregroundStyle(Palette.textSecondary)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func move(_ finding: Finding, grantID: Int64) {
        if reduceMotion {
            model.moveFinding(finding, grantID: grantID)
        } else {
            withAnimation(.easeInOut(duration: 0.16)) {
                model.moveFinding(finding, grantID: grantID)
            }
        }
    }

    @ViewBuilder
    private func actionCell(_ finding: Finding, grantID: Int64) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            if finding.action.isExecutable {
                if model.canMoveFinding(finding, grantID: grantID) {
                    Button("Move") {
                        move(finding, grantID: grantID)
                    }
                    .tint(Palette.accent)
                    .accessibilityLabel("Move \(finding.displayPath)")
                    .accessibilityInputLabels(["Move"])
                } else {
                    Text("Scan again")
                        .foregroundStyle(Palette.textSecondary)
                }
            } else {
                Text("Unavailable")
                    .foregroundStyle(Palette.textSecondary)
            }
            if let outcome = model.mutationOutcomesByFindingID[finding.id] {
                Text(outcome.status.title)
                    .font(.caption)
                    .foregroundStyle(outcome.status.style.tint)
                    .lineLimit(1)
            }
        }
    }
}

struct PreviewStatusView: View {
    var preview: PreviewStatus
    var recheck: () -> Void

    var body: some View {
        GroupBox {
            VStack(alignment: .leading, spacing: 6) {
                HStack(alignment: .firstTextBaseline) {
                    StateBadge(freshness)
                    Text(headline).fixedSize(horizontal: false, vertical: true)
                    Spacer()
                    Button("Check Again", action: recheck)
                        .accessibilityHint("Checks the folder and agent activity again without scanning.")
                }
                ForEach(preview.problems, id: \.code) { reason in
                    Text(reason.detail).fixedSize(horizontal: false, vertical: true)
                }
                if let notWatched = preview.notWatched {
                    Text(notWatched.detail)
                        .foregroundStyle(Palette.textSecondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                Text(preview.executionReason.detail)
                    .foregroundStyle(Palette.textSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        } label: {
            Text("Preview status").font(.headline)
        }
    }

    private var freshness: StateStyle {
        switch (preview.validity, preview.coverage) {
        case (.noScan, _), (_, .none):
            return StateStyle(title: "No scan", symbol: "questionmark.circle", tint: Palette.neutralState)
        case (.outdated, _):
            return StateStyle(title: "Outdated", symbol: "exclamationmark.triangle", tint: Palette.caution)
        case (.current, .partial):
            return StateStyle(title: "Partial", symbol: "exclamationmark.triangle", tint: Palette.caution)
        case (.current, .complete):
            return StateStyle(title: "Current", symbol: "checkmark.circle", tint: Palette.held)
        }
    }

    private var headline: String {
        let scanned = preview.scannedAt?.formatted(date: .abbreviated, time: .standard) ?? "an earlier scan"
        switch (preview.validity, preview.coverage) {
        case (.noScan, _), (_, .none):
            return "No preview yet."
        case (.outdated, _):
            return "Outdated. Scan again before relying on this preview."
        case (.current, .partial):
            return "Partial. Matches the scan from \(scanned), which did not cover everything."
        case (.current, .complete):
            return "Matches the scan from \(scanned)."
        }
    }
}

struct AgentsPane: View {
    @Bindable var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                VStack(alignment: .leading, spacing: 4) {
                    Text("AI agents")
                        .font(.title2)
                        .foregroundStyle(Palette.text)
                    Text("Discovery uses names and directory layout inside folders you grant. Granting a project does not grant an agent's global state folder. Contents of transcripts, history, and credentials are not read.")
                        .foregroundStyle(Palette.textSecondary)
                        .fixedSize(horizontal: false, vertical: true)
                }

                AgentRoster()

                let hints = hintButtons
                if !hints.isEmpty {
                    HStack {
                        ForEach(hints, id: \.title) { hint in
                            Button(hint.title) { model.chooseFolders(startingAt: hint.url) }
                        }
                    }
                }

                if let snapshot = model.selectedSnapshot {
                    if snapshot.agents.isEmpty {
                        SoftEmptyCopy(text: "No supported agent layout was found in the last scan of this folder. The roster above still shows what Custos knows how to recognize.")
                    }
                    ForEach(snapshot.agents) { agent in
                        agentCard(agent)
                    }
                } else {
                    SoftEmptyCopy(text: "Scan a granted folder from Overview to look for these layouts. Until then, the roster is the product story — not a blank waiting room.")
                }
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .navigationTitle("AI Agents")
    }

    private var hintButtons: [(title: String, url: URL)] {
        var rows: [(String, URL)] = []
        if let claude = model.hintedDirectory(".claude") {
            rows.append(("Choose Claude State Folder", claude))
        }
        if let codex = model.hintedDirectory(".codex") {
            rows.append(("Choose Codex State Folder", codex))
        }
        if let copilot = model.hintedDirectory(".copilot") {
            rows.append(("Choose Copilot CLI State Folder", copilot))
        }
        return rows
    }

    private func agentCard(_ agent: AgentReport) -> some View {
        GroupBox(agentFamilyTitle(agent.family)) {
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

    private func agentFamilyTitle(_ family: AgentFamily) -> String {
        switch family {
        case .claudeCode: "Claude Code"
        case .codex: "Codex"
        case .copilotCli: "Copilot CLI"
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
    @Bindable var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Activity")
                        .font(.title2)
                        .foregroundStyle(Palette.text)
                    Text("Local notes about grants and scans. File contents are not included.")
                        .foregroundStyle(Palette.textSecondary)
                }
                if model.activity.isEmpty {
                    LedgerEmpty()
                    Button("Open Overview") { model.section = .overview }
                        .buttonStyle(.borderedProminent)
                        .tint(Palette.accent)
                } else {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(model.activity) { event in
                            VStack(alignment: .leading, spacing: 4) {
                                Text(event.date, format: .dateTime)
                                    .font(.headline)
                                    .foregroundStyle(Palette.text)
                                if !event.rootPath.isEmpty {
                                    Text(event.rootPath)
                                        .font(Typeface.figures(.callout))
                                        .lineLimit(1)
                                        .truncationMode(.middle)
                                        .textSelection(.enabled)
                                }
                                Text(event.summary)
                                    .foregroundStyle(Palette.textSecondary)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                            .padding(.vertical, 12)
                            .overlay(alignment: .bottom) {
                                Rectangle().fill(Palette.hairline).frame(height: 1)
                            }
                        }
                    }
                }
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .navigationTitle("Activity")
    }
}

struct SettingsPane: View {
    @Bindable var model: AppModel
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private func restore(itemID: Int64) {
        if reduceMotion {
            model.restoreCustody(itemID: itemID)
        } else {
            withAnimation(.easeInOut(duration: 0.16)) {
                model.restoreCustody(itemID: itemID)
            }
        }
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("Settings")
                    .font(.title2)
                    .foregroundStyle(Palette.text)
                GroupBox("Granted folders") {
                    if model.grants.isEmpty {
                        SoftEmptyCopy(text: "No folders granted yet. Choose a folder to inventory names, sizes, and identifiers — never file contents.")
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
                        SoftEmptyCopy(text: "No item exclusions. Exclusions hide items from the cleanup preview only — inventory, storage totals, classification, and protection stay intact.")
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
                GroupBox("Class exclusions") {
                    if model.classExclusions.isEmpty {
                        SoftEmptyCopy(text: "No class exclusions. A class exclusion hides every finding of one class from the cleanup preview. Inventory, storage totals, and protection rules are not affected.")
                    }
                    ForEach(model.classExclusions) { exclusion in
                        HStack {
                            VStack(alignment: .leading) {
                                Text(model.classTitle(exclusion))
                                Text(model.scopeTitle(exclusion)).font(.caption).foregroundStyle(.secondary).lineLimit(1).truncationMode(.middle)
                            }
                            Spacer()
                            Button("Remove") { model.removeClassExclusion(exclusion) }
                                .accessibilityLabel("Remove class exclusion \(model.classTitle(exclusion)), \(model.scopeTitle(exclusion))")
                                .accessibilityInputLabels(["Remove"])
                        }
                    }
                }
                GroupBox("Custody") {
                    VStack(alignment: .leading, spacing: 8) {
                        SoftEmptyCopy(text: "Held items stay in the custody folder under your Custos settings directory until you restore them. This build does not expire or purge custody.")
                        if model.custodyItems.isEmpty {
                            SoftEmptyCopy(text: "Nothing is in custody yet. Move eligible items from Cleanup when a preview is current.")
                        }
                        ForEach(model.custodyItems) { item in
                            VStack(alignment: .leading, spacing: 4) {
                                HStack(alignment: .firstTextBaseline) {
                                    Text(item.sourcePath)
                                        .font(Typeface.figures(.body))
                                        .lineLimit(2)
                                        .truncationMode(.middle)
                                        .textSelection(.enabled)
                                    Spacer()
                                    StateBadge(item.state.style)
                                }
                                Text("Held at \(item.custodyPath)")
                                    .font(.caption.monospaced())
                                    .foregroundStyle(Palette.textSecondary)
                                    .lineLimit(2)
                                    .truncationMode(.middle)
                                    .textSelection(.enabled)
                                Text("Updated \(item.updatedAt, format: .dateTime)")
                                    .font(.caption)
                                    .foregroundStyle(Palette.textSecondary)
                                if let reason = item.reason, !reason.isEmpty {
                                    Text(reason)
                                        .font(.caption)
                                        .fixedSize(horizontal: false, vertical: true)
                                }
                                if let outcome = model.mutationOutcomesByCustodyID[item.id] {
                                    Label {
                                        Text(outcome.detail).fixedSize(horizontal: false, vertical: true)
                                    } icon: {
                                        Image(systemName: outcome.status.style.symbol)
                                    }
                                    .font(.callout)
                                    .foregroundStyle(outcome.status.style.tint)
                                    .accessibilityLabel(outcome.summary)
                                }
                                if item.state.isRestorable {
                                    Button("Restore") {
                                        restore(itemID: item.id)
                                    }
                                    .tint(Palette.accent)
                                    .accessibilityLabel("Restore \(item.sourcePath)")
                                    .accessibilityInputLabels(["Restore"])
                                }
                            }
                            .padding(.vertical, 4)
                        }
                        Button("Refresh Custody") { model.refreshCustody() }
                            .disabled(!model.isAvailable)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .onAppear { model.refreshCustody() }
                GroupBox("Capabilities on this Mac") {
                    VStack(alignment: .leading, spacing: 6) {
                        if model.capabilities.isEmpty {
                            SoftEmptyCopy(text: "Capabilities could not be read on this Mac.")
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
                        HStack(alignment: .firstTextBaseline, spacing: 6) {
                            Text("Custos")
                                .font(Typeface.wordmark(.title3))
                                .tracking(-0.3)
                            Text(model.build?.productVersion ?? "unknown")
                                .font(Typeface.figures(.body))
                                .foregroundStyle(Palette.textSecondary)
                        }
                        Text("Rule set \(model.build?.ruleVersion ?? "unknown")")
                            .font(.body.monospaced())
                        Text("Shared core: Rust, interface version \(CustosEngine.abiVersion)")
                            .font(.body.monospaced())
                        Text("Core features work offline. There is no account and no network service in this build.")
                        Text(model.build?.mutationEnabled == true
                            ? "Go build-cache trim entries can be moved into recoverable custody from Cleanup, and restored from Settings. Session, CLI, and C ABI paths remain available. Purge and unattended cleanup stay off."
                            : "Cleanup execution, scheduling, and automatic deletion are off.")
                        Text("Custody location and update time are listed above. This build does not claim expiry or automatic purge.")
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
