use crate::{account_file, settings_store::FileSettingsStore, snapshot_store::FileSnapshotStore};
use pr_nudger_application::{
    errors::StoreError,
    ports::{SettingsStore, SnapshotStore},
};
use pr_nudger_domain::{
    appearance::{AppearanceLevel, DarkAppearance},
    attention::AttentionCategory,
    fading::{FadeDays, Fading},
    grouping::{GroupKey, PatternKind, PatternList, PatternRule},
    identity::{Account, Actor, ActorKind, Host, Login, PullRequestRef, RepositoryName, Viewer},
    language::{LanguagePreference, Locale, ShippedLocales},
    merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, DiscussionCounts, Excerpt, FailedCheck,
        FailedChecks, MergeInputs, MergeState, PullRequestSnapshot, ReviewDecision, ReviewId,
        ReviewOpinion, ReviewRequestTarget, ReviewThread, ReviewVerdict, Snapshot, ViewerTookPart,
    },
    section::SectionKey,
    settings::{CollapseKey, Modifier, Settings, Shortcut, View},
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use proptest::{prop_assert_eq, prop_oneof, proptest, sample::select, strategy::Strategy};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};
use tempfile::tempdir;

mod round_trip;

fn host() -> Host {
    Host::new("github.com").unwrap()
}
fn login(s: &str) -> Login {
    Login::new(s).unwrap()
}
fn account(s: &str) -> Account {
    Account::new(host(), login(s))
}
fn repository() -> RepositoryName {
    RepositoryName::new("owner".into(), "project".into()).unwrap()
}

fn shipped() -> ShippedLocales {
    ShippedLocales::new(vec!["en".into(), "ja".into()]).unwrap()
}

fn preferences(account: &Account) -> Settings {
    let mut s = Settings::default_for(account.clone());
    s.set_patterns(
        PatternList::new(vec![
            PatternRule::new(PatternKind::FillInTemplate, "ABC-{id} {n}".into(), true),
            PatternRule::new(
                PatternKind::FillInTemplate,
                "DEF-{id} {n}/{total}".into(),
                false,
            ),
        ])
        .unwrap(),
    );
    s.mute(host(), repository());
    s.record_bot(login("build"));
    s.record_bot(login("lint"));
    s.set_bot_treatment(&login("build"), true).unwrap();
    s.set_language(LanguagePreference::Explicit(
        Locale::new("ja", &shipped()).unwrap(),
    ));
    s.set_view(View::ByRepository);
    for category in [
        AttentionCategory::Respond,
        AttentionCategory::Review,
        AttentionCategory::Approved,
        AttentionCategory::TeamRequest,
    ] {
        s.set_collapsed(CollapseKey::Section(SectionKey::Category(category)), true);
    }
    s.set_collapsed(
        CollapseKey::Group(
            SectionKey::Repository(repository()),
            GroupKey::new("ABC-123".into()).unwrap(),
        ),
        true,
    );
    s.set_launch_at_login(false);
    s.set_shortcut(
        Shortcut::new(
            vec![
                Modifier::Control,
                Modifier::Alt,
                Modifier::Shift,
                Modifier::Meta,
            ],
            "R".into(),
        )
        .unwrap(),
    );
    s
}

fn target(path: &str) -> OpenTarget {
    OpenTarget::new(&format!("https://github.com/{path}"), &host()).unwrap()
}
fn checks() -> FailedChecks {
    FailedChecks::new(vec![
        FailedCheck::new("build".into(), target("checks")).unwrap(),
    ])
    .unwrap()
}

fn tracked(account: &Account) -> TrackedPullRequests {
    tracked_with_counts(account, None)
}

fn tracked_with_counts(account: &Account, counts: Option<DiscussionCounts>) -> TrackedPullRequests {
    let author = Actor::new(login("alice"), ActorKind::Human, "avatar".into());
    let bot = Actor::new(login("build"), ActorKind::Bot, "bot-avatar".into());
    let comment = |id: &str, time| {
        Comment::new(
            CommentId::new(id.into()),
            bot.clone(),
            Timestamp::new(time),
            Excerpt::new(&format!("text {id}")),
            target(id),
        )
    };
    let mut requests = vec![];
    let mut readiness = BTreeMap::new();
    let mut events = BTreeMap::new();
    let states = [
        MergeState::Clean,
        MergeState::HasHooks,
        MergeState::Unstable,
        MergeState::Blocked,
        MergeState::Behind,
        MergeState::Dirty,
        MergeState::Draft,
        MergeState::Unknown,
    ];
    for (i, state) in states.into_iter().enumerate() {
        let key = PullRequestRef::new(host(), repository(), i as u32 + 1).unwrap();
        let conflict = [
            ConflictState::Mergeable,
            ConflictState::Conflicting,
            ConflictState::Unknown,
        ][i % 3];
        let decision = [
            Some(ReviewDecision::Approved),
            Some(ReviewDecision::ChangesRequested),
            Some(ReviewDecision::ReviewRequired),
            None,
        ][i % 4];
        let checks_state = [
            CheckRollup::Failing(checks()),
            CheckRollup::Passing,
            CheckRollup::Pending,
            CheckRollup::None,
        ][i % 4]
            .clone();
        let inputs = MergeInputs::new(conflict, state, decision, checks_state);
        let mut request = PullRequestSnapshot::new(
            key.clone(),
            format!("Change {i}"),
            target(&format!("pull/{i}")),
            author.clone(),
            state == MergeState::Draft,
            Timestamp::new(31),
            inputs,
        );
        if i == 0 {
            if let Some(counts) = counts {
                request = request.with_discussion_counts(counts);
            }
            request = request
                .with_reviews(
                    vec![ReviewRequestTarget::Me, ReviewRequestTarget::Team],
                    vec![
                        ReviewOpinion::new(
                            ReviewId::new("a".into()),
                            author.clone(),
                            ReviewVerdict::Approved,
                            Timestamp::new(11),
                            target("approve"),
                        ),
                        ReviewOpinion::new(
                            ReviewId::new("b".into()),
                            bot.clone(),
                            ReviewVerdict::ChangesRequested,
                            Timestamp::new(12),
                            target("changes"),
                        ),
                    ],
                )
                .with_comments(
                    vec![ReviewThread::new(
                        comment("thread", 14),
                        ViewerTookPart::Yes,
                    )],
                    vec![comment("top", 15)],
                )
                .with_viewer_latest_review(Some(Timestamp::new(17)))
                .with_latest_viewer_push(Some(Timestamp::new(16)))
                .with_seen_ids(
                    [CommentId::new("earlier".into())].into(),
                    [ReviewId::new("previous".into())].into(),
                );
        }
        requests.push(request);
        let ready = match i % 3 {
            0 => MergeReadiness::Blocked(
                Blockers::new(vec![
                    Blocker::Conflict,
                    Blocker::FailedChecks(checks()),
                    Blocker::BehindBase,
                ])
                .unwrap(),
            ),
            1 => MergeReadiness::Waiting(
                WaitReasons::new(vec![
                    WaitReason::MoreApprovalsNeeded,
                    WaitReason::ChecksRunning,
                    WaitReason::Draft,
                    WaitReason::Computing,
                    WaitReason::Unknown,
                ])
                .unwrap(),
            ),
            _ => MergeReadiness::Ready {
                non_required_check_failed: i == 2,
            },
        };
        readiness.insert(key.clone(), ready);
        events.insert(key, Timestamp::new(20 + i as i64));
    }
    let snapshot =
        Snapshot::new(Timestamp::new(35), Viewer::new(account.clone()), requests).unwrap();
    let mut t = TrackedPullRequests::new(account.clone());
    t.record_sync(snapshot, readiness, events).unwrap();
    t.record_panel_closed(Timestamp::new(23));
    t
}

#[tokio::test]
async fn accounts_and_stores_share_a_directory_without_overwriting_each_other() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("nested");
    let snapshots = FileSnapshotStore::new(dir.clone());
    let settings = FileSettingsStore::new(dir.clone(), shipped());
    let a = account("octocat");
    let b = account("Octocat");
    let full = tracked_with_counts(&a, Some(DiscussionCounts::new(7, 2)));
    let empty = TrackedPullRequests::new(b.clone());
    let prefs = preferences(&a);
    let defaults = Settings::default_for(b.clone());
    snapshots.save(&full).await.unwrap();
    snapshots.save(&empty).await.unwrap();
    settings.save(&prefs).await.unwrap();
    settings.save(&defaults).await.unwrap();
    settings.save_current_account(Some(&b)).await.unwrap();
    settings.save_current_account(Some(&a)).await.unwrap();
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 5);
    assert_eq!(
        settings.load_current_account().await.unwrap(),
        Some(a.clone())
    );
    assert_eq!(settings.load(&a).await.unwrap(), Some(prefs));
    assert_eq!(snapshots.load(&a).await.unwrap(), Some(full));
    for _ in 0..2 {
        snapshots.delete(&a).await.unwrap();
        settings.save_current_account(None).await.unwrap();
    }
    assert_eq!(settings.load_current_account().await.unwrap(), None);
    assert_eq!(snapshots.load(&a).await.unwrap(), None);
    assert_eq!(settings.load(&b).await.unwrap(), Some(defaults));
    assert_eq!(snapshots.load(&b).await.unwrap(), Some(empty));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 3);
}

fn account_login() -> impl Strategy<Value = String> {
    const NAMES: [&str; 10] = ["a", "A", "%41", "../a", "a/b", "a\\b", "_", "%", "é", "\0"];
    prop_oneof![
        select(&NAMES).prop_map(String::from),
        proptest::string::string_regex("\\PC{1,12}").unwrap()
    ]
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn account_paths_are_injective_ascii_and_stay_in_the_directory(
        left in account_login(), right in account_login(),
    ) {
        let dir = Path::new("config");
        let file_name = |name: &str| {
            let path = account_file::path(dir, "settings", &account(name));
            assert_eq!(path.parent(), Some(dir));
            let file = path.file_name().unwrap().to_str().unwrap();
            assert!(file.is_ascii());
            assert!(!file.contains(['/', '\\', '\0']));
            file.to_ascii_lowercase()
        };
        let swapped: String = left.chars().map(|c| {
            if c.is_ascii_lowercase() { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }
        }).collect();
        let escaped: String = left.bytes().map(|b| format!("%{b:02x}")).collect();
        let a = file_name(&left);
        for other in [right, swapped, escaped] {
            prop_assert_eq!(a == file_name(&other), left == other);
        }
    }
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn write(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap()
}
fn duplicate(value: &mut Value) {
    let items = value.as_array_mut().unwrap();
    items.push(items[0].clone());
}

#[tokio::test]
async fn settings_load_returns_none_and_preserves_the_file_when_rename_fails() {
    let temp = tempdir().unwrap();
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    let account = account("a");
    let path = account_file::path(temp.path(), "settings", &account);
    let bytes = b"invalid JSON";
    fs::write(&path, bytes).unwrap();
    let kept = path.with_added_extension("unreadable");
    fs::create_dir(&kept).unwrap();
    fs::write(kept.join("blocker"), b"").unwrap();

    assert_eq!(store.load(&account).await.unwrap(), None);
    assert_eq!(fs::read(path).unwrap(), bytes);
}

fn capture_warnings(log: &Path) -> (tracing::subscriber::DefaultGuard, tracing::Dispatch) {
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(fs::File::create(log).unwrap())
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    // With one dispatcher, tracing can cache a warning as disabled if another
    // test first hits its callsite on a thread without a subscriber.
    let second = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    (guard, second)
}

#[tokio::test]
async fn settings_saved_without_dark_appearance_keep_everything_else() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    let path = account_file::path(temp.path(), "settings", &a);
    fs::write(&path, include_str!("../fixtures/settings-v1.json")).unwrap();
    let log = temp.path().join("warnings");
    let _capture = capture_warnings(&log);
    assert_eq!(store.load(&a).await.unwrap(), Some(preferences(&a)));
    assert_eq!(fs::read_to_string(log).unwrap(), "");
}

#[tokio::test]
async fn settings_saved_without_fading_keep_everything_else() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    let path = account_file::path(temp.path(), "settings", &a);
    fs::write(&path, include_str!("../fixtures/settings-v1.json")).unwrap();
    let log = temp.path().join("warnings");
    let _capture = capture_warnings(&log);
    let loaded = store.load(&a).await.unwrap().unwrap();
    assert_eq!(loaded.fading(), Fading::default());
    assert_eq!(loaded, preferences(&a));
    assert_eq!(fs::read_to_string(log).unwrap(), "");
}

#[tokio::test]
async fn out_of_range_fade_days_fall_back_to_the_default() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    let path = account_file::path(temp.path(), "settings", &a);
    let mut expected = preferences(&a);
    store.save(&expected).await.unwrap();
    let mut file = read(&path);
    assert_eq!(file["version"], 1);
    assert_eq!(file["data"]["fading"], json!({"on": true, "days": 30}));
    let log = temp.path().join("warnings");
    let _capture = capture_warnings(&log);
    let mut warnings = 0;
    for on in [false, true] {
        expected.set_fading(Fading::new(on, FadeDays::new(30).unwrap()));
        for days in [-1, 0, 366, 70000] {
            file["data"]["fading"] = json!({"on": on, "days": days});
            write(&path, &file);
            let loaded = store.load(&a).await.unwrap().unwrap();
            assert_eq!(loaded.fading().is_on(), on);
            assert_eq!(loaded, expected);
            warnings += 1;
            assert_eq!(
                fs::read_to_string(&log).unwrap().matches("WARN").count(),
                warnings
            );
        }
    }
}

#[tokio::test]
async fn an_out_of_range_level_falls_back_to_the_default() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    let mut settings = preferences(&a);
    settings.set_dark_appearance(DarkAppearance::new(
        AppearanceLevel::new(20).unwrap(),
        AppearanceLevel::new(80).unwrap(),
    ));
    store.save(&settings).await.unwrap();
    let path = account_file::path(temp.path(), "settings", &a);
    let saved = read(&path);
    assert_eq!(saved["version"], 1);
    assert_eq!(
        saved["data"]["dark_appearance"],
        json!({"background": 20, "text": 80})
    );
    let log = temp.path().join("warnings");
    let _capture = capture_warnings(&log);
    for field in ["background", "text"] {
        for value in [-1, 101, 300] {
            let mut file = saved.clone();
            file["data"]["dark_appearance"][field] = json!(value);
            write(&path, &file);
            assert_eq!(store.load(&a).await.unwrap(), Some(preferences(&a)));
            assert_eq!(read(&path), file);
        }
    }
    assert_eq!(fs::read_to_string(log).unwrap().matches("WARN").count(), 6);
}

#[tokio::test]
async fn unshipped_or_empty_language_falls_back_to_match_system() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    let mut expected = preferences(&a);
    store.save(&expected).await.unwrap();
    expected.set_language(LanguagePreference::MatchSystem);
    let path = account_file::path(temp.path(), "settings", &a);
    let mut file = read(&path);
    for tag in ["fr", ""] {
        file["data"]["language"] = json!(tag);
        write(&path, &file);
        let saved = fs::read(&path).unwrap();
        assert_eq!(
            store.load(&a).await.unwrap(),
            Some(expected.clone()),
            "{tag:?}"
        );
        assert_eq!(fs::read(&path).unwrap(), saved);
    }
}

#[tokio::test]
async fn settings_reject_invalid_values_and_duplicate_keys() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSettingsStore::new(temp.path().into(), shipped());
    store.save(&preferences(&a)).await.unwrap();
    let path = account_file::path(temp.path(), "settings", &a);
    let original = read(&path);
    for (pointer, bad) in [
        ("/login", json!("other")),
        ("/data/shortcut/modifiers", json!([])),
        ("/data/shortcut/key", json!(" ")),
        ("/data/known_bots/0/0", json!("")),
        ("/data/muted_repositories/0/0", json!("bad.host")),
        ("/data/collapse_state/4/group", json!("")),
    ] {
        let mut file = original.clone();
        *file.pointer_mut(pointer).unwrap() = bad;
        write(&path, &file);
        assert_eq!(store.load(&a).await.unwrap(), None, "{pointer}");
    }
    for field in ["known_bots", "muted_repositories", "collapse_state"] {
        let mut file = original.clone();
        duplicate(&mut file["data"][field]);
        write(&path, &file);
        assert_eq!(store.load(&a).await.unwrap(), None, "{field}");
    }
}

#[tokio::test]
async fn a_stored_excerpt_longer_than_200_characters_is_cut_on_load() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSnapshotStore::new(temp.path().into());
    store.save(&tracked(&a)).await.unwrap();
    let path = account_file::path(temp.path(), "snapshot", &a);
    let pointer = "/data/snapshot/pull_requests/0/top_level_comments/0/excerpt";
    let mut file = read(&path);
    *file.pointer_mut(pointer).unwrap() = json!("a".repeat(300));
    write(&path, &file);

    let loaded = store.load(&a).await.unwrap().unwrap();
    let requests = loaded.snapshot().unwrap().pull_requests();
    let comment = &requests.values().next().unwrap().top_level_comments()[0];
    assert_eq!(comment.excerpt().as_str(), "a".repeat(200));

    store.save(&loaded).await.unwrap();
    *file.pointer_mut(pointer).unwrap() = json!("a".repeat(200));
    assert_eq!(read(&path), file);
}

#[tokio::test]
async fn snapshot_rejects_invalid_values_duplicates_and_orphaned_entries() {
    let temp = tempdir().unwrap();
    let a = account("a");
    let store = FileSnapshotStore::new(temp.path().into());
    store.save(&tracked(&a)).await.unwrap();
    let path = account_file::path(temp.path(), "snapshot", &a);
    let original = read(&path);
    for (pointer, bad) in [
        ("/login", json!("other")),
        ("/data/snapshot/viewer_login", json!("other")),
        ("/data/snapshot/pull_requests/0/reference/number", json!(0)),
        ("/data/snapshot/pull_requests/0/author/login", json!("")),
        (
            "/data/snapshot/pull_requests/0/target",
            json!("https://wrong.example/"),
        ),
        (
            "/data/snapshot/pull_requests/0/opinions/0/target",
            json!("http://github.com"),
        ),
        (
            "/data/snapshot/pull_requests/0/top_level_comments/0/target",
            json!("https://wrong.example/"),
        ),
        (
            "/data/snapshot/pull_requests/0/check_rollup/Failing",
            json!([]),
        ),
        (
            "/data/readiness/0/1/Blocked/1/FailedChecks/0/1",
            json!("https://wrong.example/"),
        ),
        ("/data/readiness/0/1/Blocked", json!([])),
        ("/data/readiness/1/1/Waiting", json!([])),
        ("/data/readiness/0/0/number", json!(999)),
        ("/data/event_times/0/0/number", json!(999)),
    ] {
        let mut file = original.clone();
        *file.pointer_mut(pointer).unwrap() = bad;
        write(&path, &file);
        assert_eq!(store.load(&a).await.unwrap(), None, "{pointer}");
    }
    for pointer in [
        "/data/readiness",
        "/data/event_times",
        "/data/snapshot/pull_requests",
        "/data/snapshot/pull_requests/0/seen_comments",
        "/data/snapshot/pull_requests/0/seen_reviews",
    ] {
        let mut file = original.clone();
        duplicate(file.pointer_mut(pointer).unwrap());
        write(&path, &file);
        assert_eq!(store.load(&a).await.unwrap(), None, "{pointer}");
    }
    for cleared in ["readiness", "event_times"] {
        let mut file = original.clone();
        file["data"]["snapshot"] = Value::Null;
        file["data"][cleared] = json!([]);
        write(&path, &file);
        assert_eq!(store.load(&a).await.unwrap(), None);
    }
}

#[tokio::test]
async fn unreadable_files_are_ignored_but_write_and_delete_errors_propagate() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let a = account("a");
    let snapshots = FileSnapshotStore::new(dir.into());
    fs::create_dir(account_file::path(dir, "snapshot", &a)).unwrap();
    assert_eq!(snapshots.load(&a).await.unwrap(), None);
    assert!(matches!(
        snapshots.save(&tracked(&a)).await,
        Err(StoreError::Failed(message)) if !message.is_empty()
    ));
    assert!(matches!(
        snapshots.delete(&a).await,
        Err(StoreError::Failed(message)) if !message.is_empty()
    ));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
}

#[tokio::test]
async fn delete_cleans_up_only_this_accounts_temporary_files() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("files");
    let store = FileSnapshotStore::new(dir.clone());
    let a = account("a");
    store.delete(&a).await.unwrap();
    store.save(&tracked(&a)).await.unwrap();
    let abandoned = dir.join(".snapshot-github.com_a.json.123456");
    let other = dir.join(".snapshot-github.com_b.json.123456");
    fs::write(&other, "keep").unwrap();
    for _ in 0..2 {
        fs::write(&abandoned, "private").unwrap();
        store.delete(&a).await.unwrap();
        assert!(!abandoned.exists());
        assert_eq!(fs::read_to_string(&other).unwrap(), "keep");
    }
    fs::create_dir(&abandoned).unwrap();
    assert!(store.delete(&a).await.is_err());
}

#[tokio::test]
async fn save_replaces_the_file_without_modifying_existing_links() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let store = FileSettingsStore::new(dir.into(), shipped());
    let target = dir.join("current-account.json");
    let old = dir.join("old");
    store
        .save_current_account(Some(&account("a")))
        .await
        .unwrap();
    fs::hard_link(&target, &old).unwrap();
    store
        .save_current_account(Some(&account("b")))
        .await
        .unwrap();
    assert_eq!(read(&old)["login"], "a");
    assert_eq!(read(&target)["login"], "b");
}

#[tokio::test]
async fn loads_version_one_settings_and_version_three_snapshots() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let a = account("a");
    let settings = FileSettingsStore::new(dir.into(), shipped());
    let snapshots = FileSnapshotStore::new(dir.into());
    fs::write(
        dir.join("current-account.json"),
        r#"{"version":1,"host":"github.com","login":"a","data":null}"#,
    )
    .unwrap();
    assert_eq!(
        settings.load_current_account().await.unwrap(),
        Some(a.clone())
    );
    for (raw, expected) in [
        (
            include_str!("../fixtures/settings-v1.json"),
            preferences(&a),
        ),
        (
            include_str!("../fixtures/defaults-v1.json"),
            Settings::default_for(a.clone()),
        ),
    ] {
        fs::write(account_file::path(dir, "settings", &a), raw).unwrap();
        assert_eq!(settings.load(&a).await.unwrap(), Some(expected));
    }
    let path = account_file::path(dir, "snapshot", &a);
    fs::write(&path, include_str!("../fixtures/snapshot-v3.json")).unwrap();
    assert_eq!(
        snapshots.load(&a).await.unwrap(),
        Some(tracked_with_counts(&a, Some(DiscussionCounts::new(7, 2))))
    );

    let mut legacy = read(&path);
    legacy["data"]["snapshot"]["pull_requests"][0]
        .as_object_mut()
        .unwrap()
        .remove("discussion_counts");
    write(&path, &legacy);
    assert_eq!(snapshots.load(&a).await.unwrap(), Some(tracked(&a)));
}

#[tokio::test]
async fn missing_files_are_silent_and_invalid_files_warn() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("files");
    let a = account("a");
    let settings = FileSettingsStore::new(dir.clone(), shipped());
    let snapshots = FileSnapshotStore::new(dir.clone());
    let log = temp.path().join("warnings");
    let _capture = capture_warnings(&log);
    assert_eq!(settings.load(&a).await.unwrap(), None);
    assert_eq!(settings.load_current_account().await.unwrap(), None);
    assert_eq!(snapshots.load(&a).await.unwrap(), None);
    assert_eq!(fs::read_to_string(&log).unwrap(), "");
    settings
        .save(&Settings::default_for(a.clone()))
        .await
        .unwrap();
    settings.save_current_account(Some(&a)).await.unwrap();
    snapshots
        .save(&TrackedPullRequests::new(a.clone()))
        .await
        .unwrap();
    let kept = account_file::path(&dir, "settings", &a).with_added_extension("unreadable");
    let paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(paths.len(), 3);
    for raw in [
        "{",
        r#"{"version":999,"data":"different schema"}"#,
        r#"{"version":1,"host":"github.com","login":"","data":null}"#,
    ] {
        for path in &paths {
            let raw = if *path == account_file::path(&dir, "snapshot", &a) {
                raw.replace(r#""version":1"#, r#""version":3"#)
            } else {
                raw.into()
            };
            fs::write(path, raw).unwrap();
        }
        assert_eq!(settings.load(&a).await.unwrap(), None);
        assert_eq!(fs::read(&kept).unwrap(), raw.as_bytes());
        assert_eq!(settings.load_current_account().await.unwrap(), None);
        assert_eq!(snapshots.load(&a).await.unwrap(), None);
    }
    for old in [
        include_str!("../fixtures/snapshot-v1.json"),
        include_str!("../fixtures/snapshot-v2.json"),
    ] {
        fs::write(account_file::path(&dir, "snapshot", &a), old).unwrap();
        assert_eq!(snapshots.load(&a).await.unwrap(), None);
    }
    let unreadable: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(Result::unwrap)
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".unreadable"))
        .map(|entry| entry.path())
        .collect();
    assert_eq!(unreadable, [kept]);
    let warnings = fs::read_to_string(log).unwrap();
    assert_eq!(warnings.matches("WARN").count(), 11);
    assert_eq!(warnings.matches("unknown format version").count(), 5);
}
