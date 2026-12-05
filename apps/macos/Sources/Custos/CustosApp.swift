import AppKit
import OSLog
import SwiftUI

@MainActor
final class CustosAppDelegate: NSObject, NSApplicationDelegate {
    let model = AppModel(stateDirectory: AppModel.defaultStateDirectory())

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag {
            model.showMainWindow()
        }
        return true
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        let scanning = model.isScanning
        let jobs = model.outstandingScanJobs
        let waiting = model.prepareForTermination { outcome in
            Self.lifecycle.notice("quit outcome=\(outcome.logName, privacy: .public) outstandingScanJobs=\(self.model.outstandingScanJobs, privacy: .public)")
            sender.reply(toApplicationShouldTerminate: true)
        }
        Self.lifecycle.notice("quit requested scanning=\(scanning, privacy: .public) outstandingScanJobs=\(jobs, privacy: .public) reply=\(waiting ? "terminateLater" : "terminateNow", privacy: .public)")
        return waiting ? .terminateLater : .terminateNow
    }

    func applicationWillTerminate(_ notification: Notification) {
        Self.lifecycle.notice("will terminate outstandingScanJobs=\(self.model.outstandingScanJobs, privacy: .public)")
    }

    static let lifecycle = Logger(subsystem: "local.custos.macos", category: "lifecycle")
}

extension TerminationOutcome {
    var logName: String {
        switch self {
        case .workersFinished: "workersFinished"
        case .timedOut: "timedOutWithWorkersStillRunning"
        }
    }
}

@main
struct CustosApp: App {
    @NSApplicationDelegateAdaptor(CustosAppDelegate.self) private var appDelegate

    var body: some Scene {
        Window("Custos", id: AppModel.mainWindowID) {
            RootView(model: appDelegate.model)
        }
        .defaultSize(width: 1100, height: 720)
        .commands {
            CommandGroup(replacing: .newItem) {}
        }
        MenuBarExtra {
            StatusMenu(model: appDelegate.model)
        } label: {
            MenuBarIcon(model: appDelegate.model)
        }
    }
}

struct MenuBarIcon: View {
    @Bindable var model: AppModel

    var body: some View {
        Image(systemName: model.isScanning ? "magnifyingglass" : "externaldrive.badge.checkmark")
            .symbolRenderingMode(.hierarchical)
            .accessibilityLabel(model.isScanning ? "Custos, scanning" : "Custos, \(model.statusLine)")
    }
}

struct StatusMenu: View {
    @Bindable var model: AppModel
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Text("Custos")
            .font(Typeface.wordmark(.headline))
        Text(model.statusLine)
            .foregroundStyle(.secondary)
        if !model.isScanning {
            Text("Sees your disk. Deletes nothing.")
                .foregroundStyle(.secondary)
        }
        Divider()
        Button("Open Custos") {
            openWindow(id: AppModel.mainWindowID)
            NSApplication.shared.activate()
        }
        if model.isScanning {
            Button("Cancel Scan") { model.cancelScan() }
                .keyboardShortcut(.cancelAction)
        } else {
            Button("Scan Selected Folder") { model.scanSelected() }
                .keyboardShortcut("r", modifiers: .command)
                .disabled(model.selectedGrant == nil || !model.isAvailable)
        }
        Divider()
        Button("Quit Custos") { NSApplication.shared.terminate(nil) }
            .keyboardShortcut("q")
    }
}
