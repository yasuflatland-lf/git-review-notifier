use crate::fixtures::shipped_locales;
use crate::strategies;
use pr_nudger_domain::language::{LanguagePreference, Locale};
use proptest::{
    collection::vec,
    prelude::*,
    sample::{select, subsequence},
};

#[test]
fn resolves_language_in_system_order() {
    let shipped = shipped_locales(&["en", "ja", "pt-BR"]);
    let system = LanguagePreference::MatchSystem;
    let explicit = LanguagePreference::Explicit(Locale::new("ja", &shipped).unwrap());
    for (preference, tags, expected) in [
        (&system, vec![], "en"),
        (&system, vec!["fr"], "en"),
        (&system, vec!["fr", "JA-JP", "en"], "ja"),
        (&system, vec!["PT-pt", "ja"], "pt-BR"),
        (&system, vec!["en-US", "ja"], "en"),
        (&explicit, vec!["en"], "ja"),
    ] {
        let tags = tags.into_iter().map(String::from).collect::<Vec<_>>();
        assert_eq!(preference.resolve(&tags, &shipped).tag(), expected);
    }
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn language_resolves_to_a_shipped_locale(
        extra in subsequence(vec!["ja", "fr", "pt-BR"], 0..=3),
        system in vec(select(vec!["ja-JP", "fr", "de", "pt", "EN-us", ""]), 0..=3),
    ) {
        let mut tags = vec!["en"];
        tags.extend(extra);
        let shipped = shipped_locales(&tags);
        let system: Vec<_> = system.into_iter().map(String::from).collect();
        let resolved = LanguagePreference::MatchSystem.resolve(&system, &shipped);
        prop_assert!(tags.contains(&resolved.tag()));

        let primary = |tag: &str| tag.split('-').next().unwrap().to_ascii_lowercase();
        if !system.iter().any(|s| tags.iter().any(|t| primary(s) == primary(t))) {
            prop_assert_eq!(resolved.tag(), "en");
        }
        for tag in tags {
            let locale = Locale::new(tag, &shipped).unwrap();
            let explicit = LanguagePreference::Explicit(locale.clone());
            prop_assert_eq!(explicit.resolve(&system, &shipped), locale);
        }
    }
}
