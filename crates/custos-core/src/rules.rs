use crate::finding::FindingKind;
use crate::text::fold;

#[derive(Debug, Clone, Copy)]
pub struct NameRule;

impl NameRule {
    pub fn is_credential(name: &str) -> bool {
        let folded = fold(name);
        let folded = folded.as_ref();
        if folded == ".env" || folded.starts_with(".env.") {
            return true;
        }
        matches!(
            folded,
            "credentials" | "credentials.json" | "id_rsa" | "id_ed25519" | "secrets.json"
        ) || folded.ends_with(".pem")
            || folded.ends_with(".p12")
    }

    pub fn is_database(name: &str) -> bool {
        let folded = fold(name);
        [".sqlite", ".sqlite3", ".sqlite-wal", ".sqlite-shm", ".db"]
            .iter()
            .any(|suffix| folded.ends_with(suffix))
    }

    pub fn protected_directory(name: &str) -> Option<FindingKind> {
        match fold(name).as_ref() {
            ".git" | ".svn" | ".hg" => Some(FindingKind::SourceControlDirectory),
            ".claude" => Some(FindingKind::ClaudeDirectory),
            ".codex" => Some(FindingKind::CodexDirectory),
            _ => None,
        }
    }

    pub fn review_directory(name: &str) -> Option<FindingKind> {
        match fold(name).as_ref() {
            "node_modules" | "__pycache__" | ".build" | "deriveddata" | ".next" | "go-build" => {
                Some(FindingKind::PackageOrBuildDirectory)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScratchpadRule;

impl ScratchpadRule {
    pub fn matches(relative_path: &str, root_path: &str, name: &str, is_directory: bool) -> bool {
        if !is_directory || fold(name) != "scratchpad" {
            return false;
        }
        let combined = if relative_path.is_empty() {
            root_path.to_owned()
        } else if root_path == "/" {
            format!("/{relative_path}")
        } else {
            format!("{root_path}/{relative_path}")
        };
        let parts: Vec<&str> = combined.split('/').filter(|part| !part.is_empty()).collect();
        let Some(scratch_index) = parts.iter().rposition(|part| fold(part) == "scratchpad") else {
            return false;
        };
        if scratch_index + 1 != parts.len() {
            return false;
        }
        let Some(uid_index) = parts.iter().position(|part| is_claude_temp_component(part)) else {
            return false;
        };
        scratch_index >= uid_index + 2
    }
}

fn is_claude_temp_component(component: &str) -> bool {
    match component.strip_prefix("claude-") {
        Some(suffix) => !suffix.is_empty() && suffix.chars().all(char::is_numeric),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratchpad_shape_requires_documented_ancestors() {
        assert!(ScratchpadRule::matches(
            "claude-501/project/session/scratchpad",
            "/private/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "scratchpad",
            "/private/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-501/scratchpad",
            "/private/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-501/project/session/scratchpad",
            "/private/tmp",
            "scratchpad",
            false
        ));
        assert!(ScratchpadRule::matches(
            "",
            "/private/tmp/claude-501/p/s/scratchpad",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-x/p/s/scratchpad",
            "/tmp",
            "scratchpad",
            true
        ));
        assert!(!ScratchpadRule::matches(
            "claude-/p/s/scratchpad",
            "/tmp",
            "scratchpad",
            true
        ));
    }

    #[test]
    fn credential_and_database_names_fold_case() {
        assert!(NameRule::is_credential(".ENV"));
        assert!(NameRule::is_credential(".env.local"));
        assert!(NameRule::is_credential("Server.PEM"));
        assert!(!NameRule::is_credential("server.key"));
        assert!(!NameRule::is_credential("environment"));
        assert!(NameRule::is_database("cache.SQLite3"));
        assert!(NameRule::is_database("state.db"));
        assert!(!NameRule::is_database("db"));
        assert_eq!(
            NameRule::protected_directory(".Git"),
            Some(FindingKind::SourceControlDirectory)
        );
        assert_eq!(
            NameRule::review_directory("DerivedData"),
            Some(FindingKind::PackageOrBuildDirectory)
        );
        assert_eq!(NameRule::review_directory("dist"), None);
        assert_eq!(NameRule::review_directory("target"), None);
    }
}
