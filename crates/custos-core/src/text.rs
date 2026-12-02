use std::borrow::Cow;

pub(crate) fn fold(value: &str) -> Cow<'_, str> {
    if value.is_ascii() {
        if value.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(value.to_ascii_lowercase())
        } else {
            Cow::Borrowed(value)
        }
    } else {
        Cow::Owned(value.to_lowercase())
    }
}

pub(crate) fn proper_ancestors(path: &str) -> impl Iterator<Item = &str> {
    let mut remaining = if path.is_empty() { None } else { Some(path) };
    std::iter::from_fn(move || {
        let current = remaining?;
        match current.rfind('/') {
            Some(index) => {
                let parent = &current[..index];
                remaining = Some(parent);
                Some(parent)
            }
            None => {
                remaining = None;
                Some("")
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ancestors_run_from_longest_to_the_root() {
        assert_eq!(
            proper_ancestors("a/b/c").collect::<Vec<_>>(),
            vec!["a/b", "a", ""]
        );
        assert_eq!(proper_ancestors("a").collect::<Vec<_>>(), vec![""]);
        assert!(proper_ancestors("").next().is_none());
    }

    #[test]
    fn folding_matches_unicode_lowercase() {
        assert_eq!(fold("NODE_MODULES"), "node_modules");
        assert_eq!(fold("plain"), "plain");
        assert_eq!(fold("\u{212A}EY.PEM"), "key.pem");
    }
}
