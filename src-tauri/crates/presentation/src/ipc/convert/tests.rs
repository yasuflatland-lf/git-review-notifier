use super::*;
use pr_nudger_application::credentials::{
    DeviceLogin, PermissionChoice, ScopeDetails, SecretToken,
};
use pr_nudger_application::session::{LoginCode, Session};
use pr_nudger_domain::search::SearchQuery;
use pr_nudger_domain::settings::Settings;
use pr_nudger_domain::{
    attention::Muted,
    display::{Collapsed, NewActivity, ReferenceText, ViewerAuthored},
    fading::{FadeDays, Fading},
    grouping::{GroupKey, PatternList, ProgressKind, SeriesProgress},
    identity::{ActorKind, Host, Login},
    language::{Locale, ShippedLocales},
    marked_text::MarkedText,
    merge_readiness::{Blockers, WaitReasons},
    open_target::OpenTarget,
    pull_request::{Excerpt, FailedCheck, FailedChecks},
    time::Timestamp,
};
use proptest::prelude::*;
use serde_json::json;
use std::time::Duration;

fn appearance() -> pr_nudger_domain::appearance::DarkAppearance {
    use pr_nudger_domain::appearance::{AppearanceLevel, DarkAppearance};
    DarkAppearance::new(
        AppearanceLevel::new(10).unwrap(),
        AppearanceLevel::new(90).unwrap(),
    )
}

#[test]
fn panel_includes_the_dark_appearance() {
    let session = Session::new(ShippedLocales::new(vec!["en".into()]).unwrap());
    let locale = Locale::new("en", session.shipped_locales()).unwrap();
    let mut panel = pr_nudger_application::build_display::panel_state(&session, &locale);
    panel.dark_appearance = appearance();
    assert_eq!(
        json!(PanelStateDto::from(&panel))["darkAppearance"],
        json!({"background":10,"text":90})
    );
}

fn host() -> Host {
    Host::new("github.com").unwrap()
}
fn target() -> OpenTarget {
    OpenTarget::new("https://github.com/acme/api/pull/1", &host()).unwrap()
}
fn repository() -> RepositoryName {
    RepositoryName::new("acme".into(), "api".into()).unwrap()
}
fn marked(text: &str) -> MarkedText {
    MarkedText::new(text.into(), vec![]).unwrap()
}

#[test]
fn permission_choice_includes_the_scope_name_and_token_url() {
    let choice = PermissionChoice {
        scope: AccessScope::PublicOnly,
        details: ScopeDetails {
            name: "scope-public".into(),
            token_page: OpenTarget::new("https://github.com/tokens/scope-public", &host()).unwrap(),
        },
    };
    assert_eq!(
        json!(PermissionChoiceDto::from(&choice)),
        json!({
            "scope":"publicOnly",
            "scopeName":"scope-public",
            "tokenUrl":"https://github.com/tokens/scope-public"
        })
    );
}

#[test]
fn panel_update_is_null_or_a_version_and_release_url() {
    use pr_nudger_application::build_display::panel_state;
    use pr_nudger_domain::update::{AppVersion, UpdateState};

    let mut session = Session::new(ShippedLocales::new(vec!["en".into()]).unwrap());
    let locale = Locale::new("en", session.shipped_locales()).unwrap();
    let payload = |session: &Session| json!(PanelStateDto::from(&panel_state(session, &locale)));
    session.set_running_version(Some(AppVersion::parse("0.2.0").unwrap()));
    assert_eq!(payload(&session).get("update"), Some(&json!(null)));
    session.set_update(UpdateState::default().with_latest(AppVersion::parse("0.3.0").unwrap()));
    assert_eq!(
        payload(&session)["update"],
        json!({
            "version": "0.3.0",
            "url": "https://github.com/yasuflatland-lf/pr-nudger/releases/tag/v0.3.0"
        })
    );
}

#[test]
fn row_preserves_optional_parts_and_converts_byte_offsets() {
    let actor = Actor::new(
        Login::new("ken").unwrap(),
        ActorKind::Human,
        "avatar".into(),
    );
    let line = ActorLine::replied(
        actor,
        2,
        Some(Excerpt::new("excerpt")),
        Timestamp::new(1234567890123),
        target(),
    )
    .unwrap();
    let status = StatusLine::new(
        MergeReadiness::Blocked(Blockers::new(vec![Blocker::Conflict]).unwrap()),
        target(),
    );
    let row = Row::new(
        PullRequestRef::new(host(), repository(), 1).unwrap(),
        MarkedText::new("é🚀 test".into(), vec![2..6, 7..11]).unwrap(),
        ReferenceText::new(None, marked("#1")),
        NewActivity::Yes,
        Muted::Yes,
        target(),
    )
    .with_viewer_authored(ViewerAuthored::Yes)
    .with_sequence(Some(Sequence::new(2, Some(3)).unwrap()));
    let reply = row
        .clone()
        .with_lines(vec![line.clone()], None, Timestamp::new(42));
    let url = target().as_str().to_owned();
    assert_eq!(
        json!(RowDto::from(&reply))["summary"],
        json!({
            "signal": {"kind": "replied", "unansweredComments": 2},
            "blockers": [],
            "lead": {"text": "ken", "ranges": []},
            "others": 0, "time": 1234567890123_i64, "url": url
        })
    );
    let row = row.with_lines(vec![line], Some(status), Timestamp::new(42));
    let entry = Entry::Row(Box::new(row.clone()));
    assert_eq!(
        json!(EntryDto::from(&entry)),
        json!({
            "kind": "row",
            "row": {
                "pullRequest": {
                    "host": "github.com",
                    "repository": {"owner": "acme", "name": "api"},
                    "number": 1
                },
                "title": {"text": "é🚀 test", "ranges": [{"start": 1, "end": 3}, {"start": 4, "end": 8}]},
                "reference": {"repository": null, "number": {"text": "#1", "ranges": []}},
                "newActivity": true,
                "fadesAt": null,
                "muted": true,
                "viewerAuthored": true,
                "url": url,
                "sequence": {"position": 2, "length": 3},
                "actorLines": [{
                    "activity": {
                        "kind": "replied",
                        "by": {
                            "login": "ken",
                            "avatarUrl": "avatar",
                            "name": {"text": "ken", "ranges": []}
                        },
                        "unansweredComments": 2,
                        "excerpt": "excerpt"
                    },
                    "time": 1234567890123_i64,
                    "url": url
                }],
                "showReference": false,
                "detailsMatched": false,
                "summary": {
                    "signal": {"kind": "replied", "unansweredComments": 2},
                    "blockers": [{"kind":"conflict"}],
                    "lead": {"text": "ken", "ranges": []},
                    "others": 0, "time": 1234567890123_i64, "url": url
                },
                "statusLine": {
                    "url": url,
                    "readiness": {"kind":"blocked", "blockers":[{"kind":"conflict"}]}
                }
            }
        })
    );
    let second = Row::new(
        PullRequestRef::new(host(), repository(), 2).unwrap(),
        marked("Follow-up"),
        ReferenceText::new(None, marked("#2")),
        NewActivity::No,
        Muted::No,
        OpenTarget::new("https://github.com/acme/api/pull/2", &host()).unwrap(),
    );
    let fading = pr_nudger_domain::fading::Fading::default();
    let dated = second
        .clone()
        .with_lines(row.actor_lines().to_vec(), None, Timestamp::new(42))
        .with_fading(fading);
    assert_eq!(
        json!(RowDto::from(&dated))["fadesAt"],
        1234567890123_i64 + 30 * 86_400_000
    );
    let key = GroupKey::new("[PLA-1".into()).unwrap();
    let rows = vec![row, second];
    let group = Group::new(key.clone(), None, rows.clone(), Collapsed::Yes, None).unwrap();
    assert!(GroupDto::from(&group).repository.is_none());
    assert_eq!(
        json!(GroupDto::from(&group)).get("progress"),
        Some(&json!(null))
    );
    for (kind, name) in [
        (ProgressKind::Merged, "merged"),
        (ProgressKind::Reviewed, "reviewed"),
    ] {
        let progress = SeriesProgress::new(kind, 1, 3).unwrap();
        let group = Group::new(
            key.clone(),
            None,
            rows.clone(),
            Collapsed::Yes,
            Some(progress),
        )
        .unwrap();
        assert_eq!(
            json!(GroupDto::from(&group))["progress"],
            json!({"kind": name, "done": 1, "total": 3})
        );
    }
    let group = Group::new(key, Some(repository()), rows, Collapsed::Yes, None).unwrap();
    let entry = json!(EntryDto::from(&Entry::Group(group)));
    assert_eq!(entry["kind"], "group");
    assert_eq!(entry["group"]["key"], "[PLA-1");
    assert_eq!(entry["group"]["label"], "PLA-1");
    assert_eq!(entry["group"]["repository"]["name"], "api");
}

#[test]
fn readiness_keeps_all_blockers_and_wait_reasons() {
    let checks =
        FailedChecks::new(vec![FailedCheck::new("lint".into(), target()).unwrap()]).unwrap();
    let blocked = MergeReadiness::Blocked(
        Blockers::new(vec![
            Blocker::Conflict,
            Blocker::FailedChecks(checks),
            Blocker::BehindBase,
        ])
        .unwrap(),
    );
    assert_eq!(
        json!(MergeReadinessDto::from(&blocked)),
        json!({"kind":"blocked","blockers":[{"kind":"conflict"},{"kind":"failedChecks","names":["lint"],"more":0},{"kind":"behindBase"}]})
    );
    let waiting = MergeReadiness::Waiting(
        WaitReasons::new(vec![
            WaitReason::MoreApprovalsNeeded,
            WaitReason::ChecksRunning,
            WaitReason::Draft,
            WaitReason::Computing,
            WaitReason::Unknown,
        ])
        .unwrap(),
    );
    assert_eq!(
        json!(MergeReadinessDto::from(&waiting)),
        json!({"kind":"waiting","reasons":[{"kind":"moreApprovalsNeeded"},{"kind":"checksRunning"},{"kind":"draft"},{"kind":"computing"},{"kind":"unknown"}]})
    );
}

#[test]
fn showing_code_never_exposes_device_code() {
    let login = DeviceLogin {
        user_code: "ABCD-EFGH".into(),
        verification: target(),
        expires_at: Timestamp::new(900000),
        interval: Duration::from_secs(5),
        device_code: SecretToken::new("private-device-code".into()),
    };
    let access = PanelAccess::Login(LoginState::ShowingCode(LoginCode::from(&login)));
    let payload = json!(PanelAccessDto::from(&access));
    assert!(!payload.to_string().contains("private-device-code"));
    assert_eq!(
        payload,
        json!({"kind":"login","state":{"kind":"showingCode","userCode":"ABCD-EFGH","verificationUrl":target().as_str(),"expiresAt":900000}})
    );
}

#[test]
fn language_preference_keeps_its_kind() {
    let locale = Locale::new("en", &ShippedLocales::new(vec!["en".into()]).unwrap()).unwrap();
    assert_eq!(
        json!(LanguagePreferenceDto::from(&LanguagePreference::Explicit(
            locale
        ))),
        json!({"kind":"explicit","locale":"en"})
    );
    assert_eq!(
        json!(LanguagePreferenceDto::from(
            &LanguagePreference::MatchSystem
        )),
        json!({"kind":"matchSystem"})
    );
}

#[test]
fn repository_and_preview_use_utf16_offsets() {
    let entry = RepositoryEntry {
        host: host(),
        repository: RepositoryName::new("🚀".into(), "api".into()).unwrap(),
        open_pull_requests: 2,
        muted: true,
        name: MarkedText::new("🚀/api".into(), std::iter::once(5..8).collect()).unwrap(),
    };
    assert_eq!(
        json!(RepositoryEntryDto::from(entry))["name"],
        json!({"text":"🚀/api","ranges":[{"start":3,"end":6}]})
    );
    let source = "🚀{id}{id}";
    let session =
        Session::new(pr_nudger_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap());
    let preview = pr_nudger_application::preview_pattern::preview(&session, source);
    let result = PatternPreviewDto::from(&preview);
    assert_eq!(json!(result)["slots"][0], json!({"start":2,"end":6}));
    assert_eq!(
        json!(result)["outcome"],
        json!({"kind":"rejected","error":{"kind":"duplicateSlot"}})
    );
}

#[test]
fn settings_state_preserves_preferences_and_account() {
    let account = Account::new(host(), Login::new("mika").unwrap());
    let shipped_locales = ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap();
    let locale = Locale::new("ja", &shipped_locales).unwrap();
    let mut settings = Settings::default_for(account.clone());
    settings.set_patterns(
        PatternList::new(vec![
            PatternRule::new(PatternKind::FillInTemplate, "PLA-{id}".into(), true),
            PatternRule::new(PatternKind::FillInTemplate, "OPS-{id}".into(), false),
        ])
        .unwrap(),
    );
    settings.mute(host(), repository());
    let trusted = Login::new("builder").unwrap();
    settings.record_bot(trusted.clone());
    settings.set_bot_treatment(&trusted, true).unwrap();
    settings.record_bot(Login::new("checker").unwrap());
    settings.set_dark_appearance(appearance());
    settings.set_fading(Fading::Off(FadeDays::new(45).unwrap()));
    settings.set_language(LanguagePreference::Explicit(locale.clone()));
    settings.set_view(View::ByRepository);
    settings.set_launch_at_login(false);
    settings.set_shortcut(
        Shortcut::new(
            vec![
                Modifier::Control,
                Modifier::Alt,
                Modifier::Shift,
                Modifier::Meta,
            ],
            "K".into(),
        )
        .unwrap(),
    );
    let state = SettingsState {
        locale,
        account,
        settings,
        scope: AccessScope::PrivateIncluded,
        shipped_locales,
    };
    assert_eq!(
        json!(SettingsStateDto::from(&state)),
        json!({
            "locale":"ja",
            "account":{"host":"github.com","login":"mika"},
            "scope":"privateIncluded",
            "otherScope":"publicOnly",
            "patterns":[
                {"kind":"fillInTemplate","source":"PLA-{id}","enabled":true},
                {"kind":"fillInTemplate","source":"OPS-{id}","enabled":false}
            ],
            "knownBots":[{"login":"builder","trusted":true},{"login":"checker","trusted":false}],
            "darkAppearance":{"background":10,"text":90},
            "fading":{"on":false,"days":45},
            "fadeDaysRange":{"min":1,"max":365},
            "defaultDarkAppearance":{"background":50,"text":50},
            "language":{"kind":"explicit","locale":"ja"},
            "view":"byRepository",
            "launchAtLogin":false,
            "shortcut":{"modifiers":["control","alt","shift","meta"],"keyLabel":"K"}
        })
    );
}

mod strategies {
    use super::*;
    use proptest::{
        collection::vec,
        sample::{select, subsequence},
    };
    use std::ops::Range;

    pub(super) fn config() -> ProptestConfig {
        ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        }
    }

    pub(super) fn text() -> impl Strategy<Value = String> {
        vec(
            select(vec!["a", "B", "1", " ", "/", "é", "日", "🚀", "👩‍💻"]),
            0..=12,
        )
        .prop_map(|pieces| pieces.concat())
    }

    pub(super) fn text_and_range() -> impl Strategy<Value = (String, Range<usize>)> {
        text()
            .prop_flat_map(|text| {
                let mut boundaries: Vec<_> = text.char_indices().map(|(i, _)| i).collect();
                boundaries.push(text.len());
                let offset = select(boundaries);
                (Just(text), offset.clone(), offset)
            })
            .prop_map(|(text, a, b)| (text, a.min(b)..a.max(b)))
    }

    fn name() -> impl Strategy<Value = String> {
        vec(
            select(vec!["a", "B", "1", "/", "é", "日", "🚀", "👩‍💻"]),
            1..=8,
        )
        .prop_map(|pieces| pieces.concat())
    }

    pub(super) fn repository() -> impl Strategy<Value = RepositoryName> {
        (name(), name()).prop_map(|(owner, name)| RepositoryName::new(owner, name).unwrap())
    }

    pub(super) fn section_key() -> impl Strategy<Value = SectionKey> {
        prop_oneof![
            select(vec![
                AttentionCategory::Respond,
                AttentionCategory::Review,
                AttentionCategory::Approved,
                AttentionCategory::ReviewFollowUp,
                AttentionCategory::TeamRequest
            ])
            .prop_map(SectionKey::Category),
            repository().prop_map(SectionKey::Repository),
        ]
    }

    pub(super) fn collapse_key() -> impl Strategy<Value = (CollapseKey, serde_json::Value)> {
        (section_key(), prop::option::of(name())).prop_map(|(section, group)| {
            let dto = serde_json::to_value(SectionKeyDto::from(&section)).unwrap();
            match group {
                None => (
                    CollapseKey::Section(section),
                    json!({"kind":"section","section":dto}),
                ),
                Some(name) => (
                    CollapseKey::Group(section, GroupKey::new(name.clone()).unwrap()),
                    json!({"kind":"group","section":dto,"group":name}),
                ),
            }
        })
    }

    pub(super) fn shortcut() -> impl Strategy<Value = Shortcut> {
        let modifiers = vec![
            Modifier::Control,
            Modifier::Alt,
            Modifier::Shift,
            Modifier::Meta,
        ];
        (
            subsequence(modifiers, 1..=4),
            select(vec!["K", "F5", "Space", "é"]),
        )
            .prop_map(|(modifiers, key)| Shortcut::new(modifiers, key.into()).unwrap())
    }

    pub(super) fn pattern_rule() -> impl Strategy<Value = PatternRule> {
        (text(), any::<bool>()).prop_map(|(source, enabled)| {
            PatternRule::new(PatternKind::FillInTemplate, source, enabled)
        })
    }
}

use strategies::{config, text, text_and_range};

fn json_round_trip<T: serde::Serialize + serde::de::DeserializeOwned>(dto: T) -> T {
    let json = serde_json::to_value(&dto).unwrap();
    let decoded: T = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&decoded).unwrap(), json);
    dto
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn utf16_positions_select_the_same_text((text, range) in text_and_range()) {
        let units: Vec<u16> = text.encode_utf16().collect();
        let dto = utf16(&text, &range);
        prop_assert!(dto.start <= dto.end);
        prop_assert!(dto.end <= units.len());
        prop_assert_eq!(String::from_utf16(&units[dto.start..dto.end]).unwrap(), &text[range]);
    }

    #[test]
    fn command_inputs_survive_the_round_trip(
        repo in strategies::repository(),
        section in strategies::section_key(),
        shortcut in strategies::shortcut(),
        rule in strategies::pattern_rule(),
        (key, json) in strategies::collapse_key(),
    ) {
        let dto = json_round_trip(RepositoryNameDto::from(&repo));
        prop_assert_eq!(RepositoryName::try_from(dto).unwrap(), repo);
        let dto = json_round_trip(SectionKeyDto::from(&section));
        prop_assert_eq!(SectionKey::try_from(dto).unwrap(), section);
        let modifiers = ShortcutDto::from(&shortcut).modifiers;
        let dto = KeyPressDto { modifiers, code: shortcut.key().into() };
        prop_assert_eq!(Shortcut::try_from(dto).ok(), Some(shortcut));
        let dto = json_round_trip(PatternRuleDto::from(&rule));
        prop_assert_eq!(PatternRule::from(dto), rule);
        let dto = serde_json::from_value::<CollapseKeyDto>(json).unwrap();
        prop_assert_eq!(CollapseKey::try_from(dto).unwrap(), key);
    }
}

#[test]
fn fixed_enums_survive_the_round_trip() {
    for view in [View::ForYou, View::ByRepository] {
        assert_eq!(View::from(json_round_trip(ViewDto::from(&view))), view);
    }
    for scope in [AccessScope::PrivateIncluded, AccessScope::PublicOnly] {
        assert_eq!(
            AccessScope::from(json_round_trip(AccessScopeDto::from(&scope))),
            scope
        );
    }
    for category in [
        AttentionCategory::Respond,
        AttentionCategory::Review,
        AttentionCategory::Approved,
        AttentionCategory::ReviewFollowUp,
        AttentionCategory::TeamRequest,
    ] {
        let dto = json_round_trip(AttentionCategoryDto::from(&category));
        assert_eq!(AttentionCategory::from(dto), category);
    }
    for modifier in [
        Modifier::Control,
        Modifier::Alt,
        Modifier::Shift,
        Modifier::Meta,
    ] {
        assert_eq!(
            Modifier::from(json_round_trip(ModifierDto::from(&modifier))),
            modifier
        );
    }
    let kind = PatternKind::FillInTemplate;
    assert_eq!(
        PatternKind::from(json_round_trip(PatternKindDto::from(&kind))),
        kind
    );
}

#[test]
fn every_variant_keeps_its_tag() {
    fn tag(value: &impl std::fmt::Debug) -> String {
        let debug = format!("{value:?}");
        let mut name = debug.split(['(', '{']).next().unwrap().trim().to_owned();
        name[..1].make_ascii_lowercase();
        name
    }

    for value in [View::ForYou, View::ByRepository] {
        match value {
            View::ForYou | View::ByRepository => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(ViewDto::from(&value)), expected);
    }

    for value in [AccessScope::PrivateIncluded, AccessScope::PublicOnly] {
        match value {
            AccessScope::PrivateIncluded | AccessScope::PublicOnly => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(AccessScopeDto::from(&value)), expected);
    }

    for value in [
        AttentionCategory::Respond,
        AttentionCategory::Review,
        AttentionCategory::Approved,
        AttentionCategory::ReviewFollowUp,
        AttentionCategory::TeamRequest,
    ] {
        match value {
            AttentionCategory::Respond
            | AttentionCategory::Review
            | AttentionCategory::Approved
            | AttentionCategory::ReviewFollowUp
            | AttentionCategory::TeamRequest => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(AttentionCategoryDto::from(&value)), expected);
    }

    for value in [ReviewRequestTarget::Me, ReviewRequestTarget::Team] {
        match value {
            ReviewRequestTarget::Me | ReviewRequestTarget::Team => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(ReviewRequestTargetDto::from(&value)), expected);
    }

    for value in [SyncPhase::Idle, SyncPhase::FirstSync, SyncPhase::Syncing] {
        match value {
            SyncPhase::Idle | SyncPhase::FirstSync | SyncPhase::Syncing => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(SyncPhaseDto::from(&value)), expected);
    }

    let pattern_kinds = [PatternKind::FillInTemplate];
    for value in pattern_kinds {
        match value {
            PatternKind::FillInTemplate => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(PatternKindDto::from(&value)), expected);
    }

    for value in [
        Modifier::Control,
        Modifier::Alt,
        Modifier::Shift,
        Modifier::Meta,
    ] {
        match value {
            Modifier::Control | Modifier::Alt | Modifier::Shift | Modifier::Meta => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(ModifierDto::from(&value)), expected);
    }

    let actor = Actor::new(
        Login::new("ken").unwrap(),
        ActorKind::Human,
        "avatar".into(),
    );
    let time = Timestamp::new(1);
    for line in [
        ActorLine::review_requested(actor.clone(), ReviewRequestTarget::Team, time, target()),
        ActorLine::replied(actor.clone(), 1, None, time, target()).unwrap(),
        ActorLine::changes_requested(actor.clone(), time, target()),
        ActorLine::approved(vec![actor], time, target()).unwrap(),
    ] {
        match line.activity() {
            ActorActivity::ReviewRequested { .. }
            | ActorActivity::Replied { .. }
            | ActorActivity::ChangesRequested { .. }
            | ActorActivity::Approved { .. } => {}
        }
        let expected = tag(line.activity());
        assert_eq!(
            json!(ActorLineDto::from(&line))["activity"]["kind"],
            expected
        );
    }

    for value in [
        WaitReason::MoreApprovalsNeeded,
        WaitReason::ChecksRunning,
        WaitReason::Draft,
        WaitReason::Computing,
        WaitReason::Unknown,
    ] {
        match value {
            WaitReason::MoreApprovalsNeeded
            | WaitReason::ChecksRunning
            | WaitReason::Draft
            | WaitReason::Computing
            | WaitReason::Unknown => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(WaitReasonDto::from(&value))["kind"], expected);
    }

    for value in [ShortcutError::Clash, ShortcutError::Unsupported] {
        match value {
            ShortcutError::Clash | ShortcutError::Unsupported => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(ShortcutErrorDto::from(&value))["kind"], expected);
    }

    for value in [
        LoginFailure::Denied,
        LoginFailure::MissingScope(AccessScope::PrivateIncluded),
        LoginFailure::NotConfigured,
        LoginFailure::Offline,
        LoginFailure::Unavailable,
    ] {
        match value {
            LoginFailure::Denied
            | LoginFailure::MissingScope(_)
            | LoginFailure::NotConfigured
            | LoginFailure::Offline
            | LoginFailure::Unavailable => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(LoginFailureDto::from(&value))["kind"], expected);
    }

    for value in [
        SyncFailure::Offline,
        SyncFailure::LoginExpired,
        SyncFailure::LoginRevoked,
        SyncFailure::RateLimited(Timestamp::new(42)),
        SyncFailure::GitHubFailing,
    ] {
        match value {
            SyncFailure::Offline
            | SyncFailure::LoginExpired
            | SyncFailure::LoginRevoked
            | SyncFailure::RateLimited(_)
            | SyncFailure::GitHubFailing => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(SyncFailureDto::from(&value))["kind"], expected);
    }

    for value in [
        TemplateError::MissingId,
        TemplateError::DuplicateSlot(Slot::Total),
        TemplateError::TotalWithoutN,
        TemplateError::NothingBeforeId,
        TemplateError::UnknownSlot("x".into()),
    ] {
        match value {
            TemplateError::MissingId
            | TemplateError::DuplicateSlot(_)
            | TemplateError::TotalWithoutN
            | TemplateError::NothingBeforeId
            | TemplateError::UnknownSlot(_) => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(TemplateErrorDto::from(value))["kind"], expected);
    }

    for value in [
        LoginState::Idle,
        LoginState::Failed(LoginFailure::Denied),
        LoginState::Done(1),
    ] {
        match value {
            LoginState::Idle
            | LoginState::Failed(_)
            | LoginState::Done(_)
            | LoginState::ShowingCode(_) => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(LoginStateDto::from(&value))["kind"], expected);
    }

    let preferences = [LanguagePreference::MatchSystem];
    for value in preferences {
        match value {
            LanguagePreference::MatchSystem | LanguagePreference::Explicit(_) => {}
        }
        let expected = tag(&value);
        assert_eq!(json!(LanguagePreferenceDto::from(&value))["kind"], expected);
    }

    assert_eq!(
        json!(LoginFailureDto::from(&LoginFailure::MissingScope(
            AccessScope::PrivateIncluded
        ))),
        json!({"kind":"missingScope","scope":"privateIncluded"})
    );
    assert_eq!(
        json!(SyncFailureDto::from(&SyncFailure::RateLimited(
            Timestamp::new(42)
        ))),
        json!({"kind":"rateLimited","reset":42})
    );
    assert_eq!(
        json!(TemplateErrorDto::from(TemplateError::DuplicateSlot(
            Slot::Total
        ))),
        json!({"kind":"duplicateSlot"})
    );
    assert_eq!(
        json!(TemplateErrorDto::from(TemplateError::UnknownSlot(
            "x".into()
        ))),
        json!({"kind":"unknownSlot"})
    );
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn the_search_query_survives_the_trip_to_the_screen(text in text()) {
        let locales = ShippedLocales::new(vec!["en".into()]).unwrap();
        let state = PanelState {
            dark_appearance: Default::default(),
            locale: Locale::new("en", &locales).unwrap(),
            access: PanelAccess::Login(LoginState::Idle),
            account: None,
            avatar_url: None,
            view: View::ForYou,
            query: SearchQuery::parse(&text),
            badge: pr_nudger_domain::attention::BadgeCount::new(0),
            tree: DisplayTree::new(vec![], vec![], None),
            sync: SyncStatus::default(),
            truncated: false,
            update: None,
        };
        prop_assert_eq!(SearchQuery::parse(&PanelStateDto::from(&state).query), state.query);
    }
}

#[test]
fn a_pattern_save_error_says_whether_the_patterns_were_rejected_or_not_saved() {
    use pr_nudger_application::{errors::StoreError, update_patterns::SavePatternsError};
    use pr_nudger_domain::grouping::{PatternKind, PatternRule};

    let rejected = PatternList::new(vec![
        PatternRule::new(PatternKind::FillInTemplate, "PLA-{id}".into(), true),
        PatternRule::new(PatternKind::FillInTemplate, "PLA-".into(), true),
    ])
    .unwrap_err();
    assert_eq!(
        json!(PatternErrorDto::from(SavePatternsError::from(rejected))),
        json!({"kind":"rejected","index":1,"error":{"kind":"missingId"}})
    );
    assert_eq!(
        json!(PatternErrorDto::from(SavePatternsError::from(
            StoreError::Failed("full".into())
        ))),
        json!({"kind":"notSaved"})
    );
}
