use async_trait::async_trait;
use pr_nudger_application::ports::SystemLanguages;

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
    async fn preferred_tags_keep_first_occurrences_in_order() {
        let mut samples = OsLanguages.preferred().await;
        samples
            .extend(["", "C", "POSIX", "en-US", "en-GB", "ja-JP", "pt-BR", "de"].map(String::from));
        let inputs = vec(select(samples), 0..=12);

        proptest!(crate::proptest_config::config(256), |(locales in inputs)| {
            let tags = preferred_tags(locales.iter().cloned());
            let excluded = ["", "C", "POSIX"];
            let mut seen = std::collections::HashSet::new();
            let mut remaining = locales.iter();
            for tag in &tags {
                prop_assert!(!excluded.contains(&tag.as_str()));
                prop_assert!(seen.insert(tag));
                prop_assert!(remaining.any(|locale| locale == tag));
            }
            for locale in &locales {
                prop_assert!(excluded.contains(&locale.as_str()) || seen.contains(locale));
            }

            let first = |tag: &String| locales.iter().position(|locale| locale == tag);
            for pair in tags.windows(2) {
                prop_assert!(first(&pair[0]) < first(&pair[1]));
            }
        });
    }
}
