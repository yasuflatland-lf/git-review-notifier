use super::*;
use grn_application::credentials::{DeviceLogin, SecretToken};
use grn_application::session::LoginCode;
use grn_domain::settings::Settings;
use grn_domain::{
    grouping::GroupKey,
    identity::{Host, Login},
    language::{Locale, ShippedLocales},
    merge_readiness::{Blockers, FailedChecks, WaitReasons},
    open_target::OpenTarget,
    time::Timestamp,
};
use serde_json::json;
use std::time::Duration;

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
fn row_preserves_optional_parts_and_converts_byte_offsets() {
    let actor = Actor::new(
        Login::new("ken").unwrap(),
        ActorKind::Human,
        "avatar".into(),
    );
    let line = ActorLine::new(
        vec![(actor, marked("ken"))],
        Action::Replied,
        Some(ReviewRequestTarget::Team),
        2,
        Some("excerpt".into()),
        Timestamp::new(1234567890123),
        target(),
    )
    .unwrap();
    let status = StatusLine::new(
        MergeReadiness::Ready {
            non_required_check_failed: true,
        },
        target(),
    );
    let row = Row::new(
        PullRequestRef::new(host(), repository(), 1).unwrap(),
        MarkedText::new("é🚀test".into(), vec![2..6, 6..10]).unwrap(),
        marked("#1"),
        Emphasis::Quiet,
        true,
        true,
        target(),
    )
    .with_viewer_authored(true)
    .with_sequence(Some(Sequence::new(2, Some(3)).unwrap()))
    .with_actor_lines(vec![line])
    .with_status_line(Some(status));
    let url = target().as_str().to_owned();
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
                "title": {"text": "é🚀test", "ranges": [{"start": 1, "end": 3}, {"start": 3, "end": 7}]},
                "reference": {"text": "#1", "ranges": []},
                "emphasis": "quiet",
                "newActivity": true,
                "muted": true,
                "viewerAuthored": true,
                "url": url,
                "sequence": {"position": 2, "length": 3},
                "actorLines": [{
                    "actors": [{
                        "login": "ken",
                        "kind": "human",
                        "avatarUrl": "avatar",
                        "name": {"text": "ken", "ranges": []}
                    }],
                    "action": "replied",
                    "reviewRequestTarget": "team",
                    "unansweredComments": 2,
                    "excerpt": "excerpt",
                    "time": 1234567890123_i64,
                    "url": url
                }],
                "statusLine": {
                    "url": url,
                    "readiness": {"kind": "ready", "nonRequiredCheckFailed": true}
                }
            }
        })
    );
    let second = Row::new(
        PullRequestRef::new(host(), repository(), 2).unwrap(),
        marked("Follow-up"),
        marked("#2"),
        Emphasis::Quiet,
        false,
        false,
        OpenTarget::new("https://github.com/acme/api/pull/2", &host()).unwrap(),
    );
    let key = GroupKey::new("[PLA-1".into()).unwrap();
    let rows = vec![row, second];
    let group = Group::new(key.clone(), None, rows.clone(), true).unwrap();
    assert!(GroupDto::from(&group).repository.is_none());
    let group = Group::new(key, Some(repository()), rows, true).unwrap();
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
        json!({"kind":"blocked","blockers":[{"kind":"conflict"},{"kind":"failedChecks","checks":[{"name":"lint","url":target().as_str()}]},{"kind":"behindBase"}]})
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
fn login_and_sync_failures_have_distinct_tags() {
    assert_eq!(
        json!(LoginStateDto::from(&LoginState::Idle)),
        json!({"kind":"idle"})
    );
    assert_eq!(
        json!(LoginStateDto::from(&LoginState::Done)),
        json!({"kind":"done"})
    );
    for (failure, expected) in [
        (LoginFailure::Denied, json!({"kind":"denied"})),
        (
            LoginFailure::MissingScope(AccessScope::PrivateIncluded),
            json!({"kind":"missingScope","scope":"privateIncluded"}),
        ),
        (LoginFailure::NotConfigured, json!({"kind":"notConfigured"})),
        (LoginFailure::Offline, json!({"kind":"offline"})),
        (LoginFailure::Unavailable, json!({"kind":"unavailable"})),
    ] {
        assert_eq!(
            json!(LoginStateDto::from(&LoginState::Failed(failure))),
            json!({"kind":"failed","failure":expected})
        );
    }
    for (failure, expected) in [
        (SyncFailure::Offline, json!({"kind":"offline"})),
        (SyncFailure::LoginExpired, json!({"kind":"loginExpired"})),
        (SyncFailure::LoginRevoked, json!({"kind":"loginRevoked"})),
        (
            SyncFailure::RateLimited(Timestamp::new(42)),
            json!({"kind":"rateLimited","reset":42}),
        ),
        (SyncFailure::GitHubFailing, json!({"kind":"gitHubFailing"})),
    ] {
        assert_eq!(json!(SyncFailureDto::from(&failure)), expected);
    }
}

#[test]
fn settings_keys_preserve_their_scope() {
    let section = CollapseKey::Section(SectionKey::Category(AttentionCategory::Review));
    let group = CollapseKey::Group(
        SectionKey::Repository(repository()),
        GroupKey::new("PLA-1".into()).unwrap(),
    );
    assert_eq!(
        json!(CollapseKeyDto::from(&section)),
        json!({"kind":"section","section":{"kind":"category","category":"review"}})
    );
    assert_eq!(
        json!(CollapseKeyDto::from(&group)),
        json!({"kind":"group","group":"PLA-1","section":{"kind":"repository","repository":{"owner":"acme","name":"api"}}})
    );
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
fn template_errors_carry_the_slot_when_applicable() {
    for (error, expected) in [
        (TemplateError::MissingId, json!({"kind":"missingId"})),
        (
            TemplateError::DuplicateSlot(Slot::Total),
            json!({"kind":"duplicateSlot","slot":"total"}),
        ),
        (
            TemplateError::TotalWithoutN,
            json!({"kind":"totalWithoutN"}),
        ),
        (
            TemplateError::NothingBeforeId,
            json!({"kind":"nothingBeforeId"}),
        ),
        (
            TemplateError::UnknownSlot("x".into()),
            json!({"kind":"unknownSlot","slot":"x"}),
        ),
    ] {
        assert_eq!(
            json!(PatternOutcomeDto::Rejected {
                error: error.into()
            }),
            json!({"kind":"rejected","error":expected})
        );
    }
}

#[test]
fn round_trip_command_inputs() {
    for view in [View::ForYou, View::ByRepository] {
        assert_eq!(View::from(ViewDto::from(&view)), view);
    }
    for scope in [AccessScope::PrivateIncluded, AccessScope::PublicOnly] {
        assert_eq!(AccessScope::from(AccessScopeDto::from(&scope)), scope);
    }
    for key in [
        CollapseKey::Section(SectionKey::Repository(repository())),
        CollapseKey::Group(
            SectionKey::Category(AttentionCategory::Respond),
            GroupKey::new("[OPS-17".into()).unwrap(),
        ),
    ] {
        assert_eq!(
            CollapseKey::try_from(CollapseKeyDto::from(&key)).unwrap(),
            key
        );
    }
    let shortcut = Shortcut::new(
        vec![
            Modifier::Control,
            Modifier::Shift,
            Modifier::Alt,
            Modifier::Meta,
        ],
        "K".into(),
    )
    .unwrap();
    assert_eq!(
        Shortcut::try_from(ShortcutDto::from(&shortcut)).ok(),
        Some(shortcut)
    );
    let rule = PatternRule::new(PatternKind::FillInTemplate, "invalid".into(), false);
    assert_eq!(PatternRule::from(PatternRuleDto::from(&rule)), rule);
}

#[test]
fn repository_and_preview_use_utf16_offsets() {
    let entry = RepositoryEntry {
        repository: RepositoryName::new("🚀".into(), "api".into()).unwrap(),
        open_pull_requests: 2,
        muted: true,
        matched: std::iter::once(5..8).collect(),
    };
    assert_eq!(
        json!(RepositoryEntryDto::from(entry))["name"],
        json!({"text":"🚀/api","ranges":[{"start":3,"end":6}]})
    );
    let source = "🚀{id}{id}";
    let session = Session::default();
    let preview = grn_application::preview_pattern::preview(&session, source);
    let result = PatternPreviewDto::new(source, preview, &session)
        .ok()
        .unwrap();
    assert_eq!(
        json!(result)["slots"][0],
        json!({"slot":"id","range":{"start":2,"end":6}})
    );
    assert_eq!(
        json!(result)["outcome"],
        json!({"kind":"rejected","error":{"kind":"duplicateSlot","slot":"id"}})
    );
}

#[test]
fn settings_state_preserves_preferences_and_account() {
    let account = Account::new(host(), Login::new("mika").unwrap());
    let shipped_locales = ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap();
    let locale = Locale::new("ja", &shipped_locales).unwrap();
    let mut settings = Settings::default_for(account.clone());
    for (source, enabled) in [("PLA-{id}", true), ("OPS-{id}", false)] {
        settings.add_pattern(PatternRule::new(
            PatternKind::FillInTemplate,
            source.into(),
            enabled,
        ));
    }
    settings.mute(host(), repository());
    let trusted = Login::new("builder").unwrap();
    settings.record_bot(trusted.clone());
    settings.set_bot_treatment(&trusted, true).unwrap();
    settings.record_bot(Login::new("checker").unwrap());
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
            "shippedLocales":["en","ja"],
            "patterns":[
                {"kind":"fillInTemplate","source":"PLA-{id}","enabled":true},
                {"kind":"fillInTemplate","source":"OPS-{id}","enabled":false}
            ],
            "mutedRepositories":[{"owner":"acme","name":"api"}],
            "knownBots":[{"login":"builder","trusted":true},{"login":"checker","trusted":false}],
            "language":{"kind":"explicit","locale":"ja"},
            "view":"byRepository",
            "launchAtLogin":false,
            "shortcut":{"modifiers":["control","alt","shift","meta"],"key":"K"}
        })
    );
}

#[test]
fn shortcut_errors_keep_their_kind() {
    assert_eq!(
        json!(ShortcutErrorDto::from(&ShortcutError::Clash)),
        json!({"kind":"clash"})
    );
    assert_eq!(
        json!(ShortcutErrorDto::from(&ShortcutError::Unsupported)),
        json!({"kind":"unsupported"})
    );
}
