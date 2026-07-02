// CSS Selector Matching - Complete implementation

use crate::Selector;

pub struct SelectorMatcher;

impl SelectorMatcher {
    /// Check if a selector matches a DOM element
    pub fn matches(selector: &Selector, tag_name: &str, classes: &[String], id: &Option<String>) -> bool {
        match selector {
            Selector::Universal => true,
            Selector::Type(name) => tag_name == name.as_str(),
            Selector::Class(name) => classes.iter().any(|c| c == name),
            Selector::Id(name) => id.as_deref() == Some(name),
            Selector::Descendant(ancestor, descendant) => {
                // This is called from the top; the caller walks ancestors
                Self::matches(descendant, tag_name, classes, id)
            }
            Selector::Child(_parent, child) => {
                Self::matches(child, tag_name, classes, id)
            }
            Selector::Group(selectors) => {
                selectors.iter().any(|s| Self::matches(s, tag_name, classes, id))
            }
        }
    }

    /// Check if a selector matches, considering ancestor chain for descendant combinator
    pub fn matches_with_ancestors(
        selector: &Selector,
        tag_name: &str,
        classes: &[String],
        id: &Option<String>,
        ancestor_tags: &[String],
        ancestor_classes: &[Vec<String>],
        ancestor_ids: &[Option<String>],
    ) -> bool {
        match selector {
            Selector::Descendant(ancestor, descendant) => {
                // Current element must match descendant part
                if !Self::matches(descendant, tag_name, classes, id) {
                    return false;
                }
                // Some ancestor must match the ancestor part
                for i in 0..ancestor_tags.len() {
                    if Self::matches(ancestor, &ancestor_tags[i], &ancestor_classes[i], &ancestor_ids[i]) {
                        return true;
                    }
                }
                false
            }
            Selector::Child(parent, child) => {
                if !Self::matches(child, tag_name, classes, id) {
                    return false;
                }
                // Direct parent must match
                if let Some(p_tag) = ancestor_tags.first() {
                    Self::matches(parent, p_tag, ancestor_classes.first().unwrap_or(&vec![]), ancestor_ids.first().unwrap_or(&None))
                } else {
                    false
                }
            }
            _ => Self::matches(selector, tag_name, classes, id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_selector() {
        assert!(SelectorMatcher::matches(&Selector::Type("div".into()), "div", &[], &None));
        assert!(!SelectorMatcher::matches(&Selector::Type("div".into()), "span", &[], &None));
    }

    #[test]
    fn test_class_selector() {
        assert!(SelectorMatcher::matches(&Selector::Class("active".into()), "div", &["active".into()], &None));
        assert!(!SelectorMatcher::matches(&Selector::Class("active".into()), "div", &[], &None));
    }

    #[test]
    fn test_id_selector() {
        assert!(SelectorMatcher::matches(&Selector::Id("main".into()), "div", &[], &Some("main".into())));
        assert!(!SelectorMatcher::matches(&Selector::Id("main".into()), "div", &[], &None));
    }

    #[test]
    fn test_universal_selector() {
        assert!(SelectorMatcher::matches(&Selector::Universal, "anything", &[], &None));
    }

    #[test]
    fn test_group_selector() {
        let group = Selector::Group(vec![
            Selector::Type("h1".into()),
            Selector::Type("h2".into()),
        ]);
        assert!(SelectorMatcher::matches(&group, "h1", &[], &None));
        assert!(SelectorMatcher::matches(&group, "h2", &[], &None));
        assert!(!SelectorMatcher::matches(&group, "p", &[], &None));
    }
}
