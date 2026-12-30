use crate::error::ValueError;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShippedLocales {
    tags: Vec<String>,
}

impl ShippedLocales {
    /// Rejects an empty list, a list without `en`, an empty tag, and a tag that appears twice.
    pub fn new(tags: Vec<String>) -> Result<Self, ValueError> {
        if tags.is_empty() {
            return Err(ValueError::EmptyShippedLocales);
        }
        if !tags.iter().any(|tag| tag == "en") {
            return Err(ValueError::MissingEnglish);
        }
        let mut seen = BTreeSet::new();
        for tag in &tags {
            if tag.is_empty() {
                return Err(ValueError::EmptyLocaleTag);
            }
            if !seen.insert(tag) {
                return Err(ValueError::DuplicateLocaleTag);
            }
        }
        Ok(Self { tags })
    }

    pub fn tags(&self) -> &[String] {
        &self.tags
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locale {
    tag: String,
}

impl Locale {
    pub fn new(tag: &str, shipped: &ShippedLocales) -> Result<Self, ValueError> {
        if !shipped.tags.iter().any(|t| t == tag) {
            return Err(ValueError::UnshippedLocale);
        }
        Ok(Locale { tag: tag.into() })
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LanguagePreference {
    MatchSystem,
    Explicit(Locale),
}

impl LanguagePreference {
    pub fn resolve(&self, system_tags: &[String], shipped: &ShippedLocales) -> Locale {
        if let Self::Explicit(locale) = self {
            return locale.clone();
        }
        for system in system_tags {
            if let Some(tag) = shipped
                .tags
                .iter()
                .find(|tag| primary_language(system).eq_ignore_ascii_case(primary_language(tag)))
            {
                return Locale::new(tag, shipped)
                    .expect("the matched tag comes from shipped locales");
            }
        }
        Locale::new("en", shipped).expect("shipped locales always include en")
    }
}

fn primary_language(tag: &str) -> &str {
    tag.split_once('-').map_or(tag, |(part, _)| part)
}
