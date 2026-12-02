import AppKit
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
        let waiting = model.prepareForTermination { _ in
            sender.reply(toApplicationShouldTerminate: true)
        }
        return waiting ? .terminateLater : .terminateNow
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
        MenuBarExtra("Custos", systemImage: "internaldrive") {
            StatusMenu(model: appDelegate.model)
        }
    }
}

struct StatusMenu: View {
    @Bindable var model: AppModel
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Text(model.statusLine)
        Divider()
        Button("Open Custos") {
            openWindow(id: AppModel.mainWindowID)
            NSApplication.shared.activate()
        }
        if model.isScanning {
            Button("Cancel Scan") { model.cancelScan() }
        } else {
            Button("Scan Selected Folder") { model.scanSelected() }
                .disabled(model.selectedGrant == nil || !model.isAvailable)
        }
        Divider()
        Button("Quit Custos") { NSApplication.shared.terminate(nil) }
            .keyboardShortcut("q")
    }
}
