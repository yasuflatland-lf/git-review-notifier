use super::{READY, request, with_requests};
use crate::session::Session;
use pr_nudger_domain::{
    appearance::{AppearanceLevel, DarkAppearance},
    fading::{FadeDays, Fading},
    grouping::{PatternKind, PatternList, PatternRule},
    identity::RepositoryName,
    pull_request::ReviewRequestTarget,
    section::SectionKey,
    settings::{CollapseKey, View},
};
use proptest::{collection::vec, prelude::*, sample::select};

pub(crate) fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

pub(crate) fn repository() -> impl Strategy<Value = RepositoryName> {
    (
        select(vec!["acme", "Acme", "beta"]),
        select(vec!["api", "API", "web"]),
    )
        .prop_map(|(owner, name)| RepositoryName::new(owner.into(), name.into()).unwrap())
}

pub(crate) fn session() -> impl Strategy<Value = Session> {
    let pull_request = (
        repository(),
        select(vec!["me", "kai"]),
        select(vec![
            "Fix retry",
            "OPS-1 first",
            "OPS-1 second",
            "Add cache",
        ]),
        any::<bool>(),
    );
    (
        vec(pull_request, 0..=6),
        any::<bool>(),
        vec(repository(), 0..=2),
        select(vec![View::ForYou, View::ByRepository]),
        select(vec![None, Some(false), Some(true)]),
    )
        .prop_map(|(requests, event, muted, view, pattern)| {
            let requests = requests
                .into_iter()
                .enumerate()
                .map(|(i, (repo, author, title, review))| {
                    let pr = request(repo, u32::try_from(i + 1).unwrap(), author, title);
                    if review {
                        pr.with_reviews(vec![ReviewRequestTarget::Me], vec![])
                    } else {
                        pr
                    }
                })
                .collect();
            let mut session = with_requests(requests, READY, event);
            let settings = session.signed_in_mut().unwrap().settings_mut();
            for repo in muted {
                settings.mute(settings.account().host().clone(), repo);
            }
            settings.set_view(view);
            if let Some(enabled) = pattern {
                settings.set_patterns(
                    PatternList::new(vec![PatternRule::new(
                        PatternKind::FillInTemplate,
                        "OPS-{id}".into(),
                        enabled,
                    )])
                    .unwrap(),
                );
            }
            session
        })
}

pub(crate) fn query() -> impl Strategy<Value = String> {
    select(vec!["", "api", "ACME we", "fix", "zzz"]).prop_map(String::from)
}

pub(crate) fn pattern_rules() -> impl Strategy<Value = Vec<PatternRule>> {
    let source = select(vec![
        "Fix-{id}",
        "[{id}] {n}/{total}",
        "{id}",
        "",
        "{bad}",
        "P-{id}{id}",
    ]);
    let rule = (source, any::<bool>()).prop_map(|(text, enabled)| {
        PatternRule::new(PatternKind::FillInTemplate, text.into(), enabled)
    });
    vec(rule, 0..=5)
}

pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

#[derive(Clone, Debug)]
pub(crate) enum SettingsChange {
    DarkAppearance(DarkAppearance),
    Fading(Fading),
    View(View),
    Muted(RepositoryName, bool),
    Collapsed(CollapseKey, bool),
    Patterns(Vec<PatternRule>),
    LaunchAtLogin(bool),
}

pub(crate) fn settings_change() -> impl Strategy<Value = SettingsChange> {
    prop_oneof![
        (0..=100u8, 0..=100u8).prop_map(|(background, text)| SettingsChange::DarkAppearance(
            DarkAppearance::new(
                AppearanceLevel::new(background).unwrap(),
                AppearanceLevel::new(text).unwrap()
            )
        )),
        (any::<bool>(), FadeDays::MIN.value()..=FadeDays::MAX.value()).prop_map(|(on, days)| {
            SettingsChange::Fading(Fading::new(on, FadeDays::new(days).unwrap()))
        }),
        select(vec![View::ForYou, View::ByRepository]).prop_map(SettingsChange::View),
        (repository(), any::<bool>()).prop_map(|(repo, muted)| SettingsChange::Muted(repo, muted)),
        (repository(), any::<bool>()).prop_map(|(repo, collapsed)| {
            SettingsChange::Collapsed(
                CollapseKey::Section(SectionKey::Repository(repo)),
                collapsed,
            )
        }),
        pattern_rules().prop_filter_map("enabled rules must parse", |rules| {
            PatternList::new(rules)
                .ok()
                .map(|list| SettingsChange::Patterns(list.into_rules()))
        }),
        any::<bool>().prop_map(SettingsChange::LaunchAtLogin),
    ]
}
