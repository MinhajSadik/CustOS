import AppKit
import CustosBridge
import SwiftUI

extension Color {
    init(light: NSColor, dark: NSColor) {
        self = Color(nsColor: NSColor(name: nil) { appearance in
            appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light
        })
    }
}

extension NSColor {
    convenience init(hex: UInt32) {
        self.init(
            srgbRed: Double((hex >> 16) & 0xFF) / 255.0,
            green: Double((hex >> 8) & 0xFF) / 255.0,
            blue: Double(hex & 0xFF) / 255.0,
            alpha: 1.0
        )
    }
}

enum Palette {
    static let bg = Color(light: NSColor(hex: 0xF6F6F3), dark: NSColor(hex: 0x1C1C1E))
    static let surface = Color(light: NSColor(hex: 0xFFFFFF), dark: NSColor(hex: 0x2A2A2D))
    static let surfaceSunken = Color(light: NSColor(hex: 0xEDEDE9), dark: NSColor(hex: 0x161618))
    static let hairline = Color(light: NSColor(hex: 0xE3E3DE), dark: NSColor(hex: 0x3A3A3D))
    static let text = Color(light: NSColor(hex: 0x1A1A1C), dark: NSColor(hex: 0xF2F2F2))
    static let textSecondary = Color(light: NSColor(hex: 0x5B5B60), dark: NSColor(hex: 0xA8A8AE))

    static let accent = Color(light: NSColor(hex: 0x0F7D87), dark: NSColor(hex: 0x38C2CD))
    static let accentEmphasis = Color(light: NSColor(hex: 0x0A5A62), dark: NSColor(hex: 0x5FD6DF))
    static let accentWash = Color(light: NSColor(hex: 0x0F7D87).withAlphaComponent(0.08),
                                  dark: NSColor(hex: 0x38C2CD).withAlphaComponent(0.14))

    static let held = Color(light: NSColor(hex: 0x0A5A62), dark: NSColor(hex: 0x5FD6DF))
    static let eligible = Color(light: NSColor(hex: 0x1E7A3D), dark: NSColor(hex: 0x49C16B))
    static let protectedState = Color(light: NSColor(hex: 0x8A5A00), dark: NSColor(hex: 0xE0A43B))
    static let neutralState = Color(light: NSColor(hex: 0x5B5B60), dark: NSColor(hex: 0xA8A8AE))
    static let caution = Color(light: NSColor(hex: 0x8A5A00), dark: NSColor(hex: 0xE0A43B))
    static let refused = Color(light: NSColor(hex: 0xB3261E), dark: NSColor(hex: 0xFF6B5E))
}

enum Typeface {
    static func wordmark(_ style: Font.TextStyle = .title2) -> Font { .system(style, design: .serif).weight(.medium) }
    static func hero(_ style: Font.TextStyle = .largeTitle) -> Font { .system(style, design: .serif).weight(.semibold) }
    static func figures(_ style: Font.TextStyle = .body) -> Font { .system(style, design: .monospaced) }
}

struct StateStyle: Equatable {
    var title: String
    var symbol: String
    var tint: Color
}

extension LifecycleState {
    var style: StateStyle {
        switch self {
        case .retained: StateStyle(title: title, symbol: "lock", tint: Palette.protectedState)
        case .reviewRequired: StateStyle(title: title, symbol: "questionmark.circle", tint: Palette.neutralState)
        case .activeHold: StateStyle(title: title, symbol: "hand.raised", tint: Palette.protectedState)
        case .unknown: StateStyle(title: title, symbol: "eye", tint: Palette.neutralState)
        case .verifiedDisposable: StateStyle(title: title, symbol: "checkmark.circle", tint: Palette.eligible)
        }
    }
}

extension CustodyState {
    var style: StateStyle {
        switch self {
        case .planned, .intentRecorded, .unresolved:
            StateStyle(title: title, symbol: "questionmark.circle", tint: Palette.neutralState)
        case .custodyConfirmed:
            StateStyle(title: title, symbol: "lock.fill", tint: Palette.held)
        case .occupiedIdentical:
            StateStyle(title: title, symbol: "tray.full", tint: Palette.held)
        case .restored:
            StateStyle(title: title, symbol: "arrow.uturn.backward", tint: Palette.held)
        case .skipped:
            StateStyle(title: title, symbol: "exclamationmark.triangle", tint: Palette.caution)
        case .refused:
            StateStyle(title: title, symbol: "xmark.octagon", tint: Palette.refused)
        }
    }
}

extension MutationStatus {
    var style: StateStyle {
        switch self {
        case .moved: StateStyle(title: title, symbol: "lock.fill", tint: Palette.held)
        case .restored: StateStyle(title: title, symbol: "arrow.uturn.backward", tint: Palette.held)
        case .occupiedIdentical: StateStyle(title: title, symbol: "tray.full", tint: Palette.held)
        case .skipped: StateStyle(title: title, symbol: "exclamationmark.triangle", tint: Palette.caution)
        case .refused: StateStyle(title: title, symbol: "xmark.octagon", tint: Palette.refused)
        }
    }
}

struct StateBadge: View {
    var style: StateStyle

    init(_ style: StateStyle) {
        self.style = style
    }

    init(title: String, symbol: String, tint: Color) {
        self.style = StateStyle(title: title, symbol: symbol, tint: tint)
    }

    var body: some View {
        HStack(spacing: 4) {
            Image(systemName: style.symbol)
                .imageScale(.small)
                .accessibilityHidden(true)
            Text(style.title)
        }
        .font(.caption)
        .foregroundStyle(style.tint)
        .padding(.horizontal, 8)
        .padding(.vertical, 2)
        .background(style.tint.opacity(0.14), in: Capsule())
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(style.title)
    }
}

struct ScanPulse: ViewModifier {
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    var active: Bool
    @State private var lifted = false

    func body(content: Content) -> some View {
        content
            .opacity(active && !reduceMotion && lifted ? 1.0 : (active && !reduceMotion ? 0.6 : 1.0))
            .onAppear { restart(active) }
            .onChange(of: active) { _, now in restart(now) }
    }

    private func restart(_ now: Bool) {
        guard now, !reduceMotion else {
            lifted = false
            return
        }
        lifted = false
        withAnimation(.easeInOut(duration: 1.2).repeatForever(autoreverses: true)) {
            lifted = true
        }
    }
}

extension View {
    func scanPulse(active: Bool) -> some View {
        modifier(ScanPulse(active: active))
    }
}
