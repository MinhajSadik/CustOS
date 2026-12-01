import CustosSession
import SwiftUI

@main
struct CustosApp: App {
    @State private var model: AppModel

    init() {
        let store = try? GrantStore.live()
        _model = State(initialValue: AppModel(store: store))
    }

    var body: some Scene {
        Window("Custos", id: "main") {
            RootView(model: model)
        }
        .defaultSize(width: 1100, height: 720)
        .commands {
            CommandGroup(replacing: .newItem) {}
        }
    }
}
