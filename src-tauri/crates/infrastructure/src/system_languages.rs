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

    #[tokio::test]
    async fn os_preferences_exclude_empty_and_placeholder_tags() {
        for tag in OsLanguages.preferred().await {
            assert!(!matches!(tag.as_str(), "" | "C" | "POSIX"), "{tag:?}");
        }
    }

    #[test]
    fn keeps_the_first_occurrence_in_preference_order() {
        let locales = ["ja-JP", "", "en-US", "C", "ja-JP", "POSIX", "en-GB"];
        assert_eq!(
            preferred_tags(locales.map(String::from)),
            ["ja-JP", "en-US", "en-GB"]
        );
    }

    #[test]
    fn no_preferences_give_an_empty_list() {
        assert!(preferred_tags([]).is_empty());
        assert!(preferred_tags(["C", "POSIX", ""].map(String::from)).is_empty());
    }
}
