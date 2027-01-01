use crate::{
    build_display::{panel_state, tray_state},
    change_dark_appearance::set_dark_appearance,
    change_fading::set_fading,
    collapse::set_collapsed,
    errors::StoreError,
    list_repositories::repositories,
    mute_repository::set_muted,
    session::Session,
    settings::set_launch_at_login,
    switch_view::set_view,
    testing::{
        Doubles, ScreenEventsCall, SettingsStoreCall,
        strategies::{self, SettingsChange},
    },
    update_patterns::{SavePatternsError, save_patterns},
};
use pr_nudger_domain::{
    display::Section,
    grouping::PatternList,
    identity::RepositoryName,
    language::Locale,
    search::SearchQuery,
    section::SectionKey,
    settings::{CollapseKey, View},
};
use proptest::prelude::*;
use std::sync::LazyLock;
use tokio::runtime::Runtime;

fn muted(session: &Session) -> impl Iterator<Item = &RepositoryName> {
    session
        .signed_in()
        .unwrap()
        .settings()
        .muted_repositories()
        .repositories()
        .iter()
        .map(|(_, repository)| repository)
}

fn expected_repositories(session: &Session) -> Vec<&RepositoryName> {
    let snapshot = session.snapshot().unwrap();
    let mut names: Vec<_> = snapshot
        .pull_requests()
        .keys()
        .map(|reference| reference.repository())
        .chain(muted(session))
        .collect();
    names.sort_unstable_by_key(|&repo| (repo.alphabetical_key(), repo));
    names.dedup();
    names
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn search_preserves_the_tray_and_panel_badge(
        mut session in strategies::session(),
        query in strategies::query(),
    ) {
        let before = tray_state(&session);
        session.signed_in_mut().unwrap().set_query(SearchQuery::parse(&query));
        let locale = Locale::new("en", session.shipped_locales()).unwrap();
        prop_assert_eq!(panel_state(&session, &locale).badge.count(), before.badge.count());
        prop_assert_eq!(tray_state(&session), before);
    }

    #[test]
    fn repository_sections_add_up_to_the_badge(mut session in strategies::session()) {
        session.signed_in_mut().unwrap().settings_mut().set_view(View::ByRepository);
        session.signed_in_mut().unwrap().set_query(SearchQuery::parse(""));
        let locale = Locale::new("en", session.shipped_locales()).unwrap();
        let panel = panel_state(&session, &locale);
        let total: u32 = panel.tree.to_do().iter().map(Section::count).sum();
        prop_assert_eq!(total, tray_state(&session).badge.count());
    }

    #[test]
    fn muting_twice_equals_muting_once(
        mut session in strategies::session(),
        repository in strategies::repository(),
    ) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(strategies::runtime);
        let ports = Doubles::default().ports();
        RUNTIME.block_on(set_muted(&ports, &mut session, repository.clone(), true));
        prop_assert!(muted(&session).any(|repo| repo == &repository));
        let once = session.signed_in().unwrap().settings().clone();
        RUNTIME.block_on(set_muted(&ports, &mut session, repository, true));
        prop_assert_eq!(session.signed_in().unwrap().settings(), &once);
    }

    #[test]
    fn unmuting_restores_an_unmuted_repository(
        mut session in strategies::session(),
        repository in strategies::repository(),
    ) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(strategies::runtime);
        prop_assume!(!muted(&session).any(|repo| repo == &repository));
        let ports = Doubles::default().ports();
        let before = session.signed_in().unwrap().settings().clone();
        RUNTIME.block_on(set_muted(&ports, &mut session, repository.clone(), true));
        prop_assert!(muted(&session).any(|repo| repo == &repository));
        RUNTIME.block_on(set_muted(&ports, &mut session, repository, false));
        prop_assert_eq!(session.signed_in().unwrap().settings(), &before);
    }

    #[test]
    fn collapse_is_idempotent_and_not_saved_while_searching(
        mut session in strategies::session(),
        repository in strategies::repository(),
        collapsed in any::<bool>(),
    ) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(strategies::runtime);
        let ports = Doubles::default().ports();
        let key = CollapseKey::Section(SectionKey::Repository(repository));
        session.signed_in_mut().unwrap().set_query(SearchQuery::parse(""));
        RUNTIME.block_on(set_collapsed(&ports, &mut session, key.clone(), collapsed));
        let once = session.signed_in().unwrap().settings().clone();
        prop_assert_eq!(once.collapse_state().keys().contains(&key), collapsed);
        RUNTIME.block_on(set_collapsed(&ports, &mut session, key.clone(), collapsed));
        prop_assert_eq!(session.signed_in().unwrap().settings(), &once);

        let search = Doubles::default();
        session.signed_in_mut().unwrap().set_query(SearchQuery::parse("fix"));
        RUNTIME.block_on(set_collapsed(&search.ports(), &mut session, key, !collapsed));
        prop_assert_eq!(session.signed_in().unwrap().settings(), &once);
        prop_assert!(search.settings_store.calls.get().is_empty());
    }

    #[test]
    fn repository_list_matches_the_snapshot_and_the_muted_set(session in strategies::session()) {
        let entries = repositories(&session, "");
        let names: Vec<_> = entries.iter().map(|entry| &entry.repository).collect();
        prop_assert_eq!(names, expected_repositories(&session));

        let snapshot = session.snapshot().unwrap();
        let total: u32 = entries.iter().map(|entry| entry.open_pull_requests).sum();
        prop_assert_eq!(total as usize, snapshot.pull_requests().len());
        for entry in entries {
            prop_assert_eq!(entry.muted, muted(&session).any(|repo| repo == &entry.repository));
            prop_assert_eq!(entry.name.text(), entry.repository.full_name());
            prop_assert!(entry.name.ranges().is_empty());
        }
    }

    #[test]
    fn a_query_keeps_the_order_of_the_full_list(
        session in strategies::session(),
        query in strategies::query(),
    ) {
        let mut remaining = repositories(&session, "").into_iter();
        for entry in repositories(&session, &query) {
            prop_assert!(remaining.any(|candidate| candidate.repository == entry.repository));
        }
    }

    #[test]
    fn patterns_change_exactly_when_every_enabled_rule_parses_and_the_save_succeeds(
        mut session in strategies::session(),
        rules in strategies::pattern_rules(),
        save_fails in any::<bool>(),
    ) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(strategies::runtime);
        let doubles = Doubles::default();
        let before = session.clone();
        let failure = StoreError::Failed("full".into());
        let invalid = rules.iter().position(|rule| rule.enabled() && rule.template().is_err());
        if save_fails && invalid.is_none() {
            doubles.settings_store.save.push(Err(failure.clone()));
        }
        let result = RUNTIME.block_on(save_patterns(&doubles.ports(), &mut session, rules.clone()));
        prop_assert_eq!(result.is_ok(), invalid.is_none() && !save_fails);
        match result {
            Ok(()) => {
                let settings = session.signed_in().unwrap().settings().clone();
                prop_assert_eq!(settings.patterns(), rules);
                prop_assert_eq!(
                    doubles.settings_store.calls.get(),
                    [SettingsStoreCall::Save(Box::new(settings))]
                );
            }
            Err(error) => {
                match error {
                    SavePatternsError::Rejected(error) => {
                        prop_assert_eq!(Some(error.index), invalid);
                        prop_assert!(doubles.settings_store.calls.get().is_empty());
                    }
                    SavePatternsError::NotSaved(error) => {
                        prop_assert_eq!(invalid, None);
                        prop_assert_eq!(error, failure);
                    }
                }
                prop_assert_eq!(session, before);
                prop_assert!(doubles.screen_events.calls.get().is_empty());
                prop_assert!(doubles.tray.calls.get().is_empty());
            }
        }
    }

    #[test]
    fn a_settings_change_is_saved_once_and_published_even_when_the_save_fails(
        mut session in strategies::session(),
        change in strategies::settings_change(),
        save_fails in any::<bool>(),
    ) {
        static RUNTIME: LazyLock<Runtime> = LazyLock::new(strategies::runtime);
        session.signed_in_mut().unwrap().set_query(SearchQuery::empty());
        let mut expected = session.signed_in().unwrap().settings().clone();
        let d = Doubles::default();
        let ports = d.ports();
        // A failed save refuses new patterns, which has its own property.
        if save_fails && !matches!(change, SettingsChange::Patterns(..)) {
            d.settings_store.save.push(Err(StoreError::Failed("full".into())));
        }
        let panel_only = matches!(change, SettingsChange::Collapsed(..));
        RUNTIME.block_on(async {
            match change {
                SettingsChange::DarkAppearance(appearance) => {
                    expected.set_dark_appearance(appearance);
                    set_dark_appearance(&ports, &mut session, appearance).await;
                }
                SettingsChange::Fading(fading) => {
                    expected.set_fading(fading);
                    set_fading(&ports, &mut session, fading).await;
                }
                SettingsChange::View(view) => {
                    expected.set_view(view);
                    set_view(&ports, &mut session, view).await;
                }
                SettingsChange::Muted(repo, muted) => {
                    let host = expected.account().host().clone();
                    if muted {
                        expected.mute(host, repo.clone());
                    } else {
                        expected.unmute(host, repo.clone());
                    }
                    set_muted(&ports, &mut session, repo, muted).await;
                }
                SettingsChange::Collapsed(key, collapsed) => {
                    expected.set_collapsed(key.clone(), collapsed);
                    set_collapsed(&ports, &mut session, key, collapsed).await;
                }
                SettingsChange::Patterns(rules) => {
                    expected.set_patterns(PatternList::new(rules.clone()).unwrap());
                    save_patterns(&ports, &mut session, rules).await.unwrap();
                }
                SettingsChange::LaunchAtLogin(enabled) => {
                    expected.set_launch_at_login(enabled);
                    set_launch_at_login(&ports, &mut session, enabled).await.unwrap();
                    assert_eq!(d.login_item.calls.get(), [enabled]);
                }
            }
        });
        prop_assert_eq!(session.signed_in().unwrap().settings(), &expected);
        prop_assert_eq!(d.settings_store.calls.get(), [SettingsStoreCall::Save(Box::new(expected.clone()))]);
        let en = Locale::new("en", session.shipped_locales()).unwrap();
        prop_assert_eq!(d.tray.calls.get(), [(tray_state(&session), en.clone())]);
        let calls = d.screen_events.calls.get();
        prop_assert_eq!(calls.len(), if panel_only { 1 } else { 2 });
        prop_assert_eq!(&calls[0], &ScreenEventsCall::PanelChanged(panel_state(&session, &en)));
        if !panel_only {
            prop_assert!(matches!(&calls[1], ScreenEventsCall::SettingsChanged(state) if state.settings == expected));
        }
    }
}
