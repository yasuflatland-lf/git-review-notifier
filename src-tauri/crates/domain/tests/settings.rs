use crate::fixtures::*;
use pr_nudger_domain::{
    appearance::{AppearanceError, AppearanceLevel, DarkAppearance},
    attention::MutedRepositories,
    fading::{FadeDays, Fading, FadingError},
    grouping::{PatternKind, PatternRule},
    identity::KnownBots,
    language::LanguagePreference,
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
fn appearance_levels_accept_zero_through_one_hundred() {
    for value in [0, 50, 100] {
        assert_eq!(AppearanceLevel::new(value).unwrap().value(), value);
    }
    assert_eq!(
        AppearanceLevel::new(101),
        Err(AppearanceError::LevelOutOfRange)
    );
}

#[test]
fn fade_days_accept_one_through_365() {
    for value in [1, 30, 365] {
        assert_eq!(FadeDays::new(value).unwrap().value(), value);
    }
    for value in [0, 366] {
        assert_eq!(FadeDays::new(value), Err(FadingError::DaysOutOfRange));
    }
}

#[test]
fn default_settings_match_the_specification() {
    let settings = Settings::default_for(account("sora"));
    assert_eq!(settings.dark_appearance().background().value(), 50);
    assert_eq!(settings.dark_appearance().text().value(), 50);
    assert!(settings.fading().is_on());
    assert_eq!(settings.fading().days().value(), 30);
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
        dark_appearance: DarkAppearance::default(),
        fading: Fading::default(),
        view: View::ForYou,
        collapse_state: CollapseState::default(),
        launch_at_login: true,
        shortcut: None,
    });
    assert_eq!(settings.patterns(), patterns);
}
