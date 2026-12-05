import SwiftUI

struct ShellHero<Actions: View>: View {
    var title: String
    var subtitle: String
    @ViewBuilder var actions: () -> Actions

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text(title)
                .font(Typeface.hero(.largeTitle))
                .foregroundStyle(Palette.text)
                .fixedSize(horizontal: false, vertical: true)
            Text(subtitle)
                .font(.body)
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: 620, alignment: .leading)
            HStack(spacing: 10) {
                actions()
            }
            .padding(.top, 2)
        }
        .padding(.vertical, 4)
        .frame(maxWidth: .infinity, alignment: .leading)
        .overlay(alignment: .leading) {
            RoundedRectangle(cornerRadius: 2, style: .continuous)
                .fill(Palette.accent)
                .frame(width: 3)
                .padding(.vertical, 6)
                .offset(x: -14)
        }
    }
}

struct PromiseItem: Identifiable {
    var id: String { title }
    var symbol: String
    var title: String
    var detail: String
}

struct PromiseStrip: View {
    var items: [PromiseItem]

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(alignment: .top, spacing: 20) {
                ForEach(items) { item in
                    promise(item)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            VStack(alignment: .leading, spacing: 14) {
                ForEach(items) { item in
                    promise(item)
                }
            }
        }
    }

    private func promise(_ item: PromiseItem) -> some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: item.symbol)
                .font(.title3)
                .foregroundStyle(Palette.accentEmphasis)
                .frame(width: 28, alignment: .center)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                Text(item.title)
                    .font(.headline)
                    .foregroundStyle(Palette.text)
                Text(item.detail)
                    .font(.callout)
                    .foregroundStyle(Palette.textSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .accessibilityElement(children: .combine)
    }
}

struct StructuralPreview: View {
    var rows: [(label: String, value: String)]

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text("What a reading looks like")
                .font(.headline)
                .foregroundStyle(Palette.text)
                .padding(.bottom, 10)
            ForEach(Array(rows.enumerated()), id: \.offset) { index, row in
                HStack(alignment: .firstTextBaseline) {
                    Text(row.label)
                        .foregroundStyle(Palette.textSecondary)
                    Spacer(minLength: 12)
                    Text(row.value)
                        .font(Typeface.figures(.body))
                        .foregroundStyle(Palette.text.opacity(0.45))
                }
                .padding(.vertical, 10)
                if index < rows.count - 1 {
                    Rectangle().fill(Palette.hairline).frame(height: 1)
                }
            }
            Text("Figures appear after you grant a folder and scan. Allocated bytes are reported honestly — not as reclaimable space.")
                .font(.callout)
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 12)
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            LinearGradient(
                colors: [Palette.surface, Palette.accentWash],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            ),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(Palette.hairline, lineWidth: 1)
        )
    }
}

struct CustodySteps: View {
    private let steps: [(symbol: String, title: String, detail: String)] = [
        ("eye", "Review", "Eligible items appear only after a scan. Protection rules still apply."),
        ("tray.and.arrow.down", "Move into custody", "Same-volume, recoverable custody. Custos does not delete."),
        ("arrow.uturn.backward", "Restore when needed", "Held items stay until you restore them. This build does not purge."),
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("How custody works")
                .font(.headline)
                .foregroundStyle(Palette.text)
            ForEach(Array(steps.enumerated()), id: \.offset) { index, step in
                HStack(alignment: .top, spacing: 12) {
                    Text("\(index + 1)")
                        .font(Typeface.figures(.callout).weight(.semibold))
                        .foregroundStyle(Palette.accentEmphasis)
                        .frame(width: 22, height: 22)
                        .background(Palette.accentWash, in: Circle())
                        .accessibilityHidden(true)
                    Image(systemName: step.symbol)
                        .foregroundStyle(Palette.accentEmphasis)
                        .frame(width: 20)
                        .accessibilityHidden(true)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(step.title)
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(Palette.text)
                        Text(step.detail)
                            .font(.callout)
                            .foregroundStyle(Palette.textSecondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .accessibilityElement(children: .combine)
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            LinearGradient(
                colors: [Palette.surface, Palette.accentWash],
                startPoint: .top,
                endPoint: .bottom
            ),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(Palette.hairline, lineWidth: 1)
        )
    }
}

struct AgentRoster: View {
    private let agents: [(symbol: String, title: String, detail: String)] = [
        ("bubble.left.and.bubble.right", "Claude Code", "Looks for project and state-home layouts by name and directory shape."),
        ("terminal", "Codex", "Looks for Codex state folders you explicitly grant."),
        ("chevron.left.forwardslash.chevron.right", "Copilot CLI", "Looks for Copilot CLI state folders you explicitly grant."),
    ]

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("Supported layouts")
                .font(.headline)
                .foregroundStyle(Palette.text)
            ForEach(Array(agents.enumerated()), id: \.offset) { _, agent in
                HStack(alignment: .top, spacing: 12) {
                    Image(systemName: agent.symbol)
                        .font(.title3)
                        .foregroundStyle(Palette.accentEmphasis)
                        .frame(width: 28)
                        .accessibilityHidden(true)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(agent.title)
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(Palette.text)
                        Text(agent.detail)
                            .font(.callout)
                            .foregroundStyle(Palette.textSecondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .accessibilityElement(children: .combine)
            }
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            LinearGradient(
                colors: [Palette.surface, Palette.accentWash],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            ),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(Palette.hairline, lineWidth: 1)
        )
    }
}

struct LedgerEmpty: View {
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 10) {
                Image(systemName: "book.closed")
                    .font(.title2)
                    .foregroundStyle(Palette.accentEmphasis)
                    .accessibilityHidden(true)
                Text("Your local ledger is empty")
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(Palette.text)
            }
            Text("Grants, scans, cancels, and restores leave short notes here. Paths may appear; file contents never do.")
                .font(.body)
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
            VStack(alignment: .leading, spacing: 8) {
                ledgerSample("Grant added", "When you choose a folder")
                ledgerSample("Scan finished", "When a reading is kept")
                ledgerSample("Scan cancelled", "When you stop before a result is kept")
            }
            .padding(.top, 4)
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            LinearGradient(
                colors: [Palette.surface, Palette.accentWash],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            ),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(Palette.hairline, lineWidth: 1)
        )
    }

    private func ledgerSample(_ title: String, _ detail: String) -> some View {
        HStack(alignment: .firstTextBaseline) {
            Circle()
                .fill(Palette.accentWash)
                .frame(width: 8, height: 8)
                .overlay(Circle().strokeBorder(Palette.accent.opacity(0.35), lineWidth: 1))
            Text(title)
                .font(.subheadline.weight(.medium))
                .foregroundStyle(Palette.text)
            Text(detail)
                .font(.callout)
                .foregroundStyle(Palette.textSecondary)
            Spacer(minLength: 0)
        }
        .accessibilityElement(children: .combine)
    }
}

struct FindingsPlaceholder: View {
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Findings surface")
                .font(.headline)
                .foregroundStyle(Palette.text)
            Text("After a scan, eligible items appear in a table with Resource, State, Items, Logical, and Action. Exclusions hide rows from this preview only — inventory and protection stay intact.")
                .font(.callout)
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
            HStack(spacing: 0) {
                column("Resource")
                column("State")
                column("Items")
                column("Logical")
                column("Action")
            }
            .padding(.vertical, 8)
            .background(Palette.surfaceSunken, in: RoundedRectangle(cornerRadius: 6, style: .continuous))
            Text("Move is calm teal and recoverable. It is never styled as deletion.")
                .font(.callout)
                .foregroundStyle(Palette.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(16)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            LinearGradient(
                colors: [Palette.surface, Palette.accentWash],
                startPoint: .top,
                endPoint: .bottom
            ),
            in: RoundedRectangle(cornerRadius: 10, style: .continuous)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(Palette.hairline, lineWidth: 1)
        )
    }

    private func column(_ title: String) -> some View {
        Text(title)
            .font(.caption.weight(.medium))
            .foregroundStyle(Palette.textSecondary)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 8)
    }
}

struct SoftEmptyCopy: View {
    var text: String

    var body: some View {
        Text(text)
            .font(.callout)
            .foregroundStyle(Palette.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

enum ProductCopy {
    static let overviewHero = "A custodian for your disk"
    static let overviewSubtitle = "Custos inventories folders you grant, reports sizes honestly, and can move eligible build-cache entries into recoverable custody. It never deletes."
    static let promises: [PromiseItem] = [
        PromiseItem(symbol: "internaldrive", title: "Inventory", detail: "Names, sizes, and identifiers — not file contents."),
        PromiseItem(symbol: "lock.shield", title: "Custody", detail: "Move is recoverable on the same volume. Restore stays yours."),
        PromiseItem(symbol: "text.badge.checkmark", title: "Honesty", detail: "No vanity reclaim counters. Same-volume moves free nothing."),
    ]
    static let readingPreview: [(label: String, value: String)] = [
        (label: "Unique allocated", value: "—"),
        (label: "Coverage", value: "Complete · Partial · Outdated"),
        (label: "Volume available", value: "—"),
        (label: "Potentially reclaimable", value: "None qualified until rules allow"),
    ]
}
