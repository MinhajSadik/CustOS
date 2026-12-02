pub fn normalize_grant_path(path: &str) -> Option<String> {
    if !path.starts_with('/') || path.contains('\0') {
        return None;
    }
    let mut components: Vec<&str> = Vec::new();
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                components.pop();
            }
            other => components.push(other),
        }
    }
    if components.is_empty() {
        return Some("/".to_owned());
    }
    Some(format!("/{}", components.join("/")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexical_normalization_matches_standardized_file_urls() {
        assert_eq!(
            normalize_grant_path("/Users/me/Projects/"),
            Some("/Users/me/Projects".to_owned())
        );
        assert_eq!(
            normalize_grant_path("/Users//me/./Projects"),
            Some("/Users/me/Projects".to_owned())
        );
        assert_eq!(
            normalize_grant_path("/Users/me/x/../Projects"),
            Some("/Users/me/Projects".to_owned())
        );
        assert_eq!(normalize_grant_path("/../.."), Some("/".to_owned()));
        assert_eq!(normalize_grant_path("/"), Some("/".to_owned()));
        assert_eq!(normalize_grant_path("relative/path"), None);
        assert_eq!(normalize_grant_path(""), None);
        assert_eq!(normalize_grant_path("/bad\0path"), None);
    }

    #[test]
    fn normalization_is_idempotent() {
        for input in ["/a/b/../c/./", "/", "/a//b", "/a/.../b"] {
            let once = normalize_grant_path(input).expect("absolute");
            assert_eq!(normalize_grant_path(&once), Some(once.clone()));
        }
    }
}
