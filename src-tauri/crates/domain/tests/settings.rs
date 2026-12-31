use crate::fixtures::*;
use grn_domain::{
    attention::MutedRepositories,
    grouping::{PatternKind, PatternList, PatternRule},
    identity::KnownBots,
    language::{LanguagePreference, Locale},
    pull_request::{ReviewVerdict, Snapshot},
    settings::*,
    time::Timestamp,
};
use std::collections::BTreeMap;

#[test]
fn shortcut_equality_ignores_modifier_order_and_repetition() {
    use Modifier::{Control, Shift};

    let shortcut = Shortcut::new(vec![Control, Shift], "K".into()).unwrap();
    let reordered = Shortcut::new(vec![Shift, Control, Control], "K".into()).unwrap();
    assert_eq!(shortcut, reordered);
}

#[test]
fn default_settings_match_the_specification() {
    let settings = Settings::default_for(account("sora"));
    assert!(settings.patterns().is_empty());
    assert!(settings.launch_at_login());
    assert!(settings.shortcut().is_none());
    assert_eq!(settings.view(), View::ForYou);
    assert_eq!(settings.language(), &LanguagePreference::MatchSystem);
    assert!(settings.collapse_state().keys().is_empty());
    assert!(settings.known_bots().bots().is_empty());
    assert!(settings.muted_repositories().repositories().is_empty());
}

#[test]
fn recording_a_known_bot_keeps_its_treatment() {
    let mut settings = Settings::default_for(account("sora"));
    settings.record_bot(login("sora[bot]"));
    assert!(!settings.known_bots().bots()[&login("sora[bot]")]);
    settings
        .set_bot_treatment(&login("sora[bot]"), true)
        .unwrap();
    settings.record_bot(login("sora[bot]"));
    assert!(settings.known_bots().bots()[&login("sora[bot]")]);
}

#[test]
fn bots_are_recorded_from_every_actor_source() {
    let time = Timestamp::new(10);
    let pr = pull_request("platform", 1, "author[bot]", "Title", 1)
        .with_reviews(
            vec![],
            vec![opinion(
                "review",
                "reviewer[bot]",
                10,
                ReviewVerdict::Approved,
            )],
        )
        .with_comments(
            vec![review_thread("thread", "thread[bot]", 10, "")],
            vec![comment("top", "top[bot]", 10, "")],
        );
    let snapshot = Snapshot::new(
        time,
        viewer("sora"),
        vec![pr, pull_request("platform", 2, "sora", "Title", 1)],
    )
    .unwrap();
    let mut settings = Settings::default_for(account("sora"));
    assert!(settings.record_bots(&snapshot));
    let mut expected = BTreeMap::from([
        (login("author[bot]"), false),
        (login("reviewer[bot]"), false),
        (login("thread[bot]"), false),
        (login("top[bot]"), false),
    ]);
    assert_eq!(settings.known_bots().bots(), &expected);

    let reviewer = login("reviewer[bot]");
    settings.set_bot_treatment(&reviewer, true).unwrap();
    expected.insert(reviewer, true);
    assert!(!settings.record_bots(&snapshot));
    assert_eq!(settings.known_bots().bots(), &expected);
}

#[test]
fn restore_rebuilds_settings_from_their_parts() {
    let mut settings = Settings::default_for(account("sora"));
    settings.set_patterns(
        PatternList::new(vec![PatternRule::new(
            PatternKind::FillInTemplate,
            "PLA-{id}".into(),
            false,
        )])
        .unwrap(),
    );
    settings.mute(host(), repository("platform"));
    let bot = login("helper[bot]");
    settings.record_bot(bot.clone());
    settings.set_bot_treatment(&bot, true).unwrap();
    settings.set_collapsed(collapse_key(), true);
    settings.set_view(View::ByRepository);
    settings.set_launch_at_login(false);
    settings.set_shortcut(Shortcut::new(vec![Modifier::Control], "K".into()).unwrap());
    let locale = Locale::new("ja", &shipped_locales(&["en", "ja"])).unwrap();
    settings.set_language(LanguagePreference::Explicit(locale));

    let parts = SettingsParts {
        account: settings.account().clone(),
        patterns: settings.patterns().to_vec(),
        muted_repositories: settings.muted_repositories().clone(),
        known_bots: settings.known_bots().clone(),
        language: settings.language().clone(),
        view: settings.view(),
        collapse_state: settings.collapse_state().clone(),
        launch_at_login: settings.launch_at_login(),
        shortcut: settings.shortcut().cloned(),
    };
    assert_eq!(Settings::restore(parts), settings);
}

#[test]
fn restore_keeps_patterns_as_saved() {
    let patterns = vec![
        PatternRule::new(PatternKind::FillInTemplate, "{id}".into(), true),
        PatternRule::new(PatternKind::FillInTemplate, "PLA-{id}".into(), false),
    ];
    let settings = Settings::restore(SettingsParts {
        account: account("sora"),
        patterns: patterns.clone(),
        muted_repositories: MutedRepositories::default(),
        known_bots: KnownBots::default(),
        language: LanguagePreference::MatchSystem,
        view: View::ForYou,
        collapse_state: CollapseState::default(),
        launch_at_login: true,
        shortcut: None,
    });
    assert_eq!(settings.patterns(), patterns);
}
