import Foundation

public enum ScratchpadRule {
    /// Documented macOS shape: `/private/tmp/claude-<uid>/<project>/<session>/scratchpad/`.
    /// At least one path component must sit between the temp component and `scratchpad`.
    public static func matches(relativePath: String, rootPath: String, name: String, isDirectory: Bool) -> Bool {
        guard isDirectory, name.lowercased() == "scratchpad" else { return false }
        let combined: String
        if relativePath.isEmpty {
            combined = rootPath
        } else if rootPath == "/" {
            combined = "/" + relativePath
        } else {
            combined = rootPath + "/" + relativePath
        }
        let parts = combined.split(separator: "/").map(String.init)
        guard let scratchIndex = parts.lastIndex(where: { $0.lowercased() == "scratchpad" }),
              scratchIndex == parts.count - 1,
              let uidIndex = parts.firstIndex(where: isClaudeTempComponent)
        else { return false }
        return scratchIndex - uidIndex >= 2
    }

    private static func isClaudeTempComponent(_ component: String) -> Bool {
        guard component.hasPrefix("claude-") else { return false }
        let suffix = component.dropFirst("claude-".count)
        return !suffix.isEmpty && suffix.allSatisfy(\.isNumber)
    }
}
