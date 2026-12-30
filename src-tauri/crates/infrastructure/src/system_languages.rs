use async_trait::async_trait;
use grn_application::ports::SystemLanguages;

pub struct OsLanguages;

#[async_trait]
impl SystemLanguages for OsLanguages {
    async fn preferred(&self) -> Vec<String> {
        preferred_tags(sys_locale::get_locales())
    }
}

fn preferred_tags(locales: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut tags = Vec::new();
    for tag in locales {
        if !matches!(tag.as_str(), "" | "C" | "POSIX") && !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{collection::vec, prelude::*, sample::select};

    #[tokio::test]
    async fn os_preferences_exclude_empty_and_placeholder_tags() {
        for tag in OsLanguages.preferred().await {
            assert!(!matches!(tag.as_str(), "" | "C" | "POSIX"), "{tag:?}");
        }
    }

    proptest! {
        #![proptest_config(crate::proptest_config::config(256))]

        #[test]
        fn preferred_tags_keep_first_occurrences_in_order(
            locales in vec(
                select(vec!["", "C", "POSIX", "en-US", "en-GB", "ja-JP", "pt-BR", "de"]),
                0..=12,
            ),
        ) {
            let input = locales.iter().copied().map(String::from);
            let tags = preferred_tags(input);
            let excluded = ["", "C", "POSIX"];
            let mut seen = std::collections::HashSet::new();
            let mut remaining = locales.iter();
            for tag in &tags {
                prop_assert!(!excluded.contains(&tag.as_str()));
                prop_assert!(seen.insert(tag.as_str()));
                prop_assert!(remaining.any(|&locale| locale == tag));
            }
            for locale in &locales {
                prop_assert!(excluded.contains(locale) || seen.contains(locale));
            }

            let first = |tag: &String| locales.iter().position(|&locale| locale == tag);
            for pair in tags.windows(2) {
                prop_assert!(first(&pair[0]) < first(&pair[1]));
            }
        }
    }
}
