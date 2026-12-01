import CustosCore
import Foundation

enum NameRule {
    static func isCredential(_ name: String) -> Bool {
        let folded = name.lowercased()
        if folded == ".env" || folded.hasPrefix(".env.") { return true }
        switch folded {
        case "credentials", "credentials.json", "id_rsa", "id_ed25519", "secrets.json":
            return true
        default:
            return folded.hasSuffix(".pem") || folded.hasSuffix(".p12")
        }
    }

    static func isDatabase(_ name: String) -> Bool {
        let folded = name.lowercased()
        return folded.hasSuffix(".sqlite")
            || folded.hasSuffix(".sqlite3")
            || folded.hasSuffix(".sqlite-wal")
            || folded.hasSuffix(".sqlite-shm")
            || folded.hasSuffix(".db")
    }

    static func protectedDirectory(_ name: String) -> FindingKind? {
        switch name.lowercased() {
        case ".git", ".svn", ".hg":
            .sourceControlDirectory
        case ".claude":
            .claudeDirectory
        case ".codex":
            .codexDirectory
        default:
            nil
        }
    }

    static func reviewDirectory(_ name: String) -> FindingKind? {
        switch name.lowercased() {
        case "node_modules", "__pycache__", ".build", "deriveddata", ".next", "go-build":
            .packageOrBuildDirectory
        default:
            nil
        }
    }
}

public enum CleanupPlanFactory {
    public static let statement = "No cleanup action is available. Custos has not qualified a disposable resource class or a safe move and restore. This preview does not change files."

    public static func make(findings: [Finding], excludedPaths: [String]) -> CleanupPlan {
        var kept: [Finding] = []
        var excluded = 0
        let ordered = findings.sorted { left, right in
            if left.relativePath == right.relativePath { return left.kind.rawValue < right.kind.rawValue }
            return left.relativePath < right.relativePath
        }
        for finding in ordered {
            if excludedPaths.contains(where: { PathScope.covers(path: finding.relativePath, prefix: $0) }) {
                excluded += 1
                continue
            }
            kept.append(blocked(finding))
        }
        return CleanupPlan(
            ruleVersion: CustosContract.ruleVersion,
            findings: kept,
            excludedCount: excluded,
            executableCount: 0,
            potentiallyReclaimableBytes: nil,
            statement: statement
        )
    }

    public static func blocked(_ finding: Finding) -> Finding {
        var copy = finding
        if copy.state == .verifiedDisposable {
            copy.state = .reviewRequired
            copy.reasons.append(
                Reason(
                    code: "downgraded.disposable-not-qualified",
                    detail: "A disposable label is not enabled. No resource class has passed attribution, mutation, and recovery qualification."
                )
            )
        }
        copy.action = .unavailable(
            Reason(
                code: "action.unavailable.mutation-not-qualified",
                detail: "Custos cannot move, quarantine, or delete this item. Safe mutation and recovery have not been qualified."
            )
        )
        return copy
    }
}
