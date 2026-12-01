/// Join non-empty CSS class slices into a single whitespace-normalized string.
pub fn cn(classes: &[&str]) -> String {
    classes
        .iter()
        .flat_map(|segment| segment.split_whitespace())
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Join optional CSS class slices, skipping `None` and empty values.
pub fn cn_opt(classes: &[Option<&str>]) -> String {
    classes
        .iter()
        .flatten()
        .flat_map(|segment| segment.split_whitespace())
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{cn, cn_opt};

    #[test]
    fn joins_and_trims_classes() {
        assert_eq!(
            cn(&["px-4  py-2", "", "  bg-indigo-600 "]),
            "px-4 py-2 bg-indigo-600"
        );
    }

    #[test]
    fn skips_none_optional_classes() {
        assert_eq!(
            cn_opt(&[Some("btn"), None, Some("btn-primary")]),
            "btn btn-primary"
        );
    }
}
