//! Decorative job names never become selection or action identities.
use crate::polling::JobView;

pub(super) fn friendly_title(view: &JobView) -> Option<String> {
    let (leaf, parents) = view.path.split_last()?;
    let raw = view.snapshot.as_ref()?.display_name.as_deref()?;
    let alias = raw.trim();
    if alias.is_empty()
        || alias.chars().take(513).count() > 512
        || raw.chars().any(char::is_control)
        || alias == leaf
    {
        return None;
    }
    Some(
        parents
            .iter()
            .map(String::as_str)
            .chain([alias])
            .collect::<Vec<_>>()
            .join(" / "),
    )
}
/// query is already lowercased by the monitor search field.
pub(super) fn matches(view: &JobView, enabled: bool, query: &str) -> bool {
    view.path.join(" / ").to_lowercase().contains(query)
        || (enabled
            && friendly_title(view).is_some_and(|title| title.to_lowercase().contains(query)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jenkins::JobSnapshot;
    fn view(alias: Option<&str>) -> JobView {
        JobView {
            path: vec!["Folder".into(), "feature/foo".into()],
            snapshot: Some(
                serde_json::from_value::<JobSnapshot>(
                    serde_json::json!({"name":"feature/foo","displayName":alias,"color":"blue"}),
                )
                .unwrap(),
            ),
            last_success: None,
            error: None,
        }
    }
    #[test]
    fn aliases_are_bounded_plain_leaf_text_with_predictable_fallback() {
        assert_eq!(
            friendly_title(&view(Some("  API / <release>  "))),
            Some("Folder / API / <release>".into())
        );
        for alias in [
            None,
            Some(""),
            Some("   "),
            Some("feature/foo"),
            Some("\nrelease"),
            Some("release\t"),
            Some("a\0b"),
        ] {
            assert_eq!(friendly_title(&view(alias)), None);
        }
        let boundary = "界".repeat(512);
        assert_eq!(
            friendly_title(&view(Some(&boundary))),
            Some(format!("Folder / {boundary}"))
        );
        assert_eq!(friendly_title(&view(Some(&"界".repeat(513)))), None);
        let mut empty = view(Some("alias"));
        empty.path.clear();
        assert_eq!(friendly_title(&empty), None);
        let mut absent = view(Some("alias"));
        absent.snapshot = None;
        assert_eq!(friendly_title(&absent), None);
    }
    #[test]
    fn search_keeps_raw_hierarchy_and_only_enables_visible_aliases() {
        let view = view(Some("Déploiement"));
        assert!(matches(&view, false, "feature/foo"));
        assert!(!matches(&view, false, "déploiement"));
        assert!(matches(&view, true, "déploiement"));
        assert!(matches(&view, true, "folder"));
        assert!(!matches(&view, true, "missing"));
        assert!(!matches(&self::view(None), true, "missing"));
    }
}
