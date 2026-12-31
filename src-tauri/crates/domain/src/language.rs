use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LanguageError {
    #[error("no shipped locales")]
    EmptyShippedLocales,
    #[error("missing en locale")]
    MissingEnglish,
    #[error("empty locale tag")]
    EmptyLocaleTag,
    #[error("locale tag listed twice")]
    DuplicateLocaleTag,
    #[error("locale is not shipped")]
    UnshippedLocale,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShippedLocales {
    tags: Vec<String>,
}

impl ShippedLocales {
    /// Rejects an empty list, a list without `en`, an empty tag, and a tag that appears twice.
    pub fn new(tags: Vec<String>) -> Result<Self, LanguageError> {
        if tags.is_empty() {
            return Err(LanguageError::EmptyShippedLocales);
        }
        if !tags.iter().any(|tag| tag == "en") {
            return Err(LanguageError::MissingEnglish);
        }
        let mut seen = BTreeSet::new();
        for tag in &tags {
            if tag.is_empty() {
                return Err(LanguageError::EmptyLocaleTag);
            }
            if !seen.insert(tag) {
                return Err(LanguageError::DuplicateLocaleTag);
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
    pub fn new(tag: &str, shipped: &ShippedLocales) -> Result<Self, LanguageError> {
        if !shipped.tags.iter().any(|t| t == tag) {
            return Err(LanguageError::UnshippedLocale);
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
