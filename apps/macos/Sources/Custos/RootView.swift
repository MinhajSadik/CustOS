import CustosBridge
import SwiftUI

struct RootView: View {
    @Bindable var model: AppModel
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        NavigationSplitView {
            List(AppSection.allCases, selection: $model.section) { section in
                Label(section.title, systemImage: section.symbol)
                    .tag(section)
            }
            .navigationSplitViewColumnWidth(min: 180, ideal: 210, max: 260)
            .listStyle(.sidebar)
        } detail: {
            detail
                .frame(minWidth: 520, maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        }
        .onAppear { model.registerWindowOpener(openWindow) }
    }

    @ViewBuilder
    private var detail: some View {
        switch model.section {
        case .overview: OverviewPane(model: model)
        case .cleanup: CleanupPane(model: model)
        case .agents: AgentsPane(model: model)
        case .activity: ActivityPane(model: model)
        case .settings: SettingsPane(model: model)
        }
    }
}

struct OverviewPane: View {
    @Bindable var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                header
                if let blockingError = model.blockingError {
                    Notice(text: blockingError, symbol: "exclamationmark.triangle")
                }
                if let notice = model.notice {
                    Notice(text: notice, symbol: "info.circle")
                }
                if model.grants.isEmpty {
                    ContentUnavailableView {
                        Label("No folder granted", systemImage: "folder.badge.plus")
                    } description: {
                        Text("Choose a folder to inventory. Custos reads names, sizes, and identifiers. It does not read file contents, and it does not delete anything.")
                    } actions: {
                        Button("Choose Folder") { model.chooseFolders() }
                            .keyboardShortcut(.defaultAction)
                            .disabled(!model.isAvailable)
                    }
                } else {
                    grantPicker
                    scanControls
                    if let snapshot = model.selectedSnapshot {
                        coverage(snapshot)
                        storage(snapshot)
                        volume(snapshot)
                    } else if case .idle = model.phase {
                        Text("This folder has not been scanned in this session.")
                            .foregroundStyle(.secondary)
                    }
                }
                host
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .navigationTitle("Overview")
    }

    private var header: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text("Read-only inventory")
                .font(.title2)
            Text("This version lists what is in the folders you grant. It cannot move, quarantine, or delete files.")
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    private var grantPicker: some View {
        Picker("Folder", selection: $model.selectedGrantID) {
            ForEach(model.grants) { grant in
                Text(grant.path).tag(Optional(grant.id))
            }
        }
        .pickerStyle(.menu)
        .accessibilityLabel("Granted folder")
    }

    private var scanControls: some View {
        HStack {
            Button("Scan") { model.scanSelected() }
                .disabled(model.isScanning || model.selectedGrant == nil || !model.isAvailable)
                .keyboardShortcut("r", modifiers: .command)
            Button("Cancel") { model.cancelScan() }
                .disabled(!model.isScanning)
                .keyboardShortcut(.cancelAction)
            if case .scanning(let visited) = model.phase {
                ProgressView()
                    .controlSize(.small)
                Text("Visited \(visited) entries")
                    .monospacedDigit()
                    .foregroundStyle(.secondary)
                    .accessibilityLabel("Scan in progress. Visited \(visited) entries.")
            }
            Spacer()
            Button("Choose Folder") { model.chooseFolders() }
                .disabled(!model.isAvailable)
        }
    }

    private func coverage(_ snapshot: ScanSnapshot) -> some View {
        GroupBox("Coverage") {
            VStack(alignment: .leading, spacing: 6) {
                Text(snapshot.isComplete ? "Complete for the granted folder, within the scan limits." : "Partial. Decisions below depend only on what was visited.")
                Text("Visited \(snapshot.visitedEntries) entries.")
                    .monospacedDigit()
                ForEach(snapshot.notes, id: \.self) { note in
                    Text(note.explanation)
                }
                ForEach(snapshot.gaps, id: \.self) { gap in
                    Text(gap.explanation)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func storage(_ snapshot: ScanSnapshot) -> some View {
        GroupBox("Storage") {
            Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 6) {
                row("Logical bytes", ByteText.binary(snapshot.totals.namedLogicalBytes), "Sum of regular-file lengths. Hard links are counted once per name.")
                row("Unique logical bytes", ByteText.binary(snapshot.totals.uniqueLogicalBytes), "Each file identity is counted once.")
                row("Unique allocated bytes", ByteText.binary(snapshot.totals.uniqueAllocatedBytes), "Allocated blocks reported for each unique regular file. Clones, snapshots, and shared extents can still share physical space.")
                row("Unshared allocated bytes", withUnreported(ByteText.binary(snapshot.totals.uniquePrivateBytes), snapshot.totals.privateSizeUnknown), privateBytesHelp(snapshot.totals))
                row("Files that may share blocks", withUnreported("\(snapshot.totals.mayShareBlockFiles)", snapshot.totals.shareFlagUnknown), sharedFilesHelp(snapshot.totals))
                row("Potentially reclaimable", "None qualified", "No resource class is approved for cleanup.")
                row("In quarantine", "Not enabled", "Quarantine is not available in this version.")
                row("Observed free-space change", "Not measured", "A same-volume move would not be counted as freed space.")
            }
        }
    }

    private func volume(_ snapshot: ScanSnapshot) -> some View {
        GroupBox("Volume") {
            VStack(alignment: .leading, spacing: 6) {
                if let available = snapshot.volume.availableBytes {
                    Text("Available \(ByteText.binary(available))")
                        .monospacedDigit()
                }
                if let total = snapshot.volume.totalBytes {
                    Text("Capacity \(ByteText.binary(total))")
                        .monospacedDigit()
                        .foregroundStyle(.secondary)
                }
                if let fileSystem = snapshot.volume.fileSystem {
                    Text(fileSystem).foregroundStyle(.secondary)
                }
                Text("This is the available capacity reported by statfs for the scanned volume. It is not space Custos can reclaim.")
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
                if let failure = snapshot.volume.failure {
                    Text(failure)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private var host: some View {
        GroupBox("This Mac") {
            Grid(alignment: .leading, horizontalSpacing: 16, verticalSpacing: 6) {
                if let host = model.host {
                    row("macOS", host.operatingSystemVersion, "Reported by this process.")
                    row("Architecture", host.architecture, "")
                    if let memory = host.physicalMemoryBytes {
                        row("Memory", ByteText.binary(memory), "")
                    }
                    if let modelName = host.modelIdentifier {
                        row("Model", modelName, "")
                    }
                } else {
                    row("macOS", "Unavailable", "Host facts could not be read.")
                }
            }
        }
    }

    private func privateBytesHelp(_ totals: StorageTotals) -> String {
        let meaning = "Bytes of each unique regular file that APFS reports are not held by a clone or snapshot. This is not space Custos can reclaim."
        guard totals.privateSizeUnknown > 0 else { return meaning }
        return meaning + " The file system did not report this for \(totals.privateSizeUnknown) files, so they are not included."
    }

    private func sharedFilesHelp(_ totals: StorageTotals) -> String {
        let meaning = "Unique regular files that APFS marks as possibly sharing blocks with another file, for example a clone."
        guard totals.shareFlagUnknown > 0 else { return meaning }
        return meaning + " The file system did not report this for \(totals.shareFlagUnknown) files, so the count may be higher."
    }

    private func withUnreported(_ value: String, _ unreported: UInt64) -> String {
        guard unreported > 0 else { return value }
        return "\(value), \(unreported) not reported"
    }

    private func row(_ label: String, _ value: String, _ help: String) -> some View {
        GridRow {
            Text(label)
            Text(value)
                .monospacedDigit()
                .gridColumnAlignment(.trailing)
                .accessibilityLabel("\(label) \(value)")
        }
        .help(help)
    }
}

enum ByteText {
    static func binary(_ bytes: Int64) -> String {
        ByteCountFormatter.string(fromByteCount: bytes, countStyle: .binary)
    }

    static func binary(_ bytes: UInt64) -> String {
        ByteCountFormatter.string(fromByteCount: Int64(clamping: bytes), countStyle: .binary)
    }
}

struct Notice: View {
    var text: String
    var symbol: String

    var body: some View {
        Label {
            Text(text).fixedSize(horizontal: false, vertical: true)
        } icon: {
            Image(systemName: symbol)
        }
        .padding(10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(.quaternary.opacity(0.35), in: RoundedRectangle(cornerRadius: 8))
    }
}
