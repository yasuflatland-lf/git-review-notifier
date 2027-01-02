use crate::fixtures::*;
use crate::strategies;

use pr_nudger_domain::{
    attention::{
        Attention,
        AttentionCategory::{self, *},
        Counted, Muted, MutedRepositories,
    },
    display::{
        ActorActivity, DisplayInput, DisplayItem, DisplayTree, Entry, Row, RowSignal, build,
        preview_rows,
    },
    fading::{FadeDays, Fading},
    grouping::{
        GroupKey, PatternKind, PatternRule, PreviewGroup, PreviewMember, ProgressKind, Sequence,
        SeriesProgress, SeriesProgressIndex, apply_patterns, series_progress,
    },
    identity::{KnownBots, PullRequestRef, Viewer},
    marked_text::MarkedText,
    merge_readiness::{Blocker, MergeReadiness, WaitReason},
    pull_request::{
        Excerpt, FailedCheck, FailedChecks, PullRequestSnapshot,
        ReviewRequestTarget::{Me, Team},
        ReviewVerdict, Snapshot,
    },
    search::SearchQuery,
    section::SectionKey::{Category, Repository},
    settings::{
        CollapseKey, CollapseState,
        View::{self, *},
    },
    time::Timestamp,
    tracking::TrackedPullRequests,
};
use proptest::prelude::*;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

fn item(pr: &PullRequestSnapshot, category: AttentionCategory, counted: bool) -> DisplayItem<'_> {
    DisplayItem {
        pull_request: pr,
        attention: Attention::new(category, Counted::from(counted), Muted::No).unwrap(),
        readiness: &READY,
        has_new_activity: false,
    }
}

fn patterns() -> [PatternRule; 2] {
    ["P-{id} {n}/{total}", "P-{id}"]
        .map(|s| PatternRule::new(PatternKind::FillInTemplate, s.into(), true))
}

fn tree(items: &[DisplayItem<'_>], view: View, query: &str) -> DisplayTree {
    tree_with_options(
        items,
        view,
        query,
        &SeriesProgressIndex::default(),
        Fading::default(),
    )
}

fn tree_with_options(
    items: &[DisplayItem<'_>],
    view: View,
    query: &str,
    progress: &SeriesProgressIndex,
    fading: Fading,
) -> DisplayTree {
    let patterns = patterns();
    let collapse = CollapseState::new(vec![
        CollapseKey::Section(Repository(repository("api"))),
        CollapseKey::Group(
            Repository(repository("api")),
            GroupKey::new("P-1".into()).unwrap(),
        ),
        CollapseKey::Section(Category(Review)),
        CollapseKey::Group(Category(Review), GroupKey::new("P-1".into()).unwrap()),
    ])
    .unwrap();
    let items = items
        .iter()
        .cloned()
        .map(|item| (item.pull_request.reference(), item))
        .collect();
    build(&DisplayInput {
        items: &items,
        viewer: &viewer("sora"),
        bots: &KnownBots::new(vec![(login("ci[bot]"), true)]).unwrap(),
        patterns: &patterns,
        progress,
        fading,
        muted: &MutedRepositories::new(vec![(host(), repository("silent"))]).unwrap(),
        collapse: &collapse,
        view,
        query: &SearchQuery::parse(query),
    })
}

fn rows(entry: &Entry) -> &[Row] {
    match entry {
        Entry::Row(row) => std::slice::from_ref(row),
        Entry::Group(group) => group.rows(),
    }
}
fn first(tree: &DisplayTree) -> &Row {
    let section = tree
        .to_do()
        .first()
        .or_else(|| tree.watching().first())
        .unwrap();
    &rows(&section.entries()[0])[0]
}
fn order(tree: &DisplayTree) -> Vec<Vec<u32>> {
    tree.to_do()[0]
        .entries()
        .iter()
        .map(|e| rows(e).iter().map(|r| r.pull_request().number()).collect())
        .collect()
}

#[test]
fn preview_rows_reuse_the_panel_row_rules() {
    let first = pull_request("silent", 12, "lee", "Fix P-7 2/2", 10);
    let second = pull_request("silent", 11, "lee", "P-7 1/2 Add tests", 11);
    let mine = pull_request("mine", 3, "sora", "P-7 0/2 Draft", 12);
    let missing = pull_request("silent", 4, "lee", "P-7 1/2 Gone", 9);
    let account = account("sora");
    let mut tracked = TrackedPullRequests::new(account.clone());
    let muted = MutedRepositories::new(vec![(host(), repository("silent"))]).unwrap();
    let member = |request: &PullRequestSnapshot, position: Option<u32>, matched| PreviewMember {
        pull_request: request.reference().clone(),
        sequence: position.map(|n| Sequence::new(n, Some(2)).unwrap()),
        matched,
    };
    let mut group = PreviewGroup {
        key: GroupKey::new("P-7".into()).unwrap(),
        members: vec![
            member(&first, Some(2), 4..11),
            member(&missing, Some(1), 0..7),
            member(&second, Some(1), 0..7),
        ],
    };
    assert!(preview_rows(&group, &tracked, &muted).rows.is_empty());

    let snapshot = Snapshot::new(
        Timestamp::new(20),
        Viewer::new(account),
        vec![first.clone(), second.clone(), mine.clone()],
    )
    .unwrap();
    tracked
        .record_sync(
            snapshot,
            BTreeMap::new(),
            BTreeMap::from([(second.reference().clone(), Timestamp::new(20))]),
        )
        .unwrap();

    let preview = preview_rows(&group, &tracked, &muted);
    assert_eq!(preview.key, group.key);
    assert_eq!(preview.shared_repository, Some(repository("silent")));
    assert_eq!(preview.rows.len(), 2);
    for row in &preview.rows {
        assert!(row.summary().is_none());
        assert_eq!(row.fades_at(), None);
        assert!(!row.details_matched());
    }

    group.members.push(member(&mine, None, 0..7));
    let mixed = preview_rows(&group, &tracked, &muted);
    assert_eq!(mixed.shared_repository, None);
    assert_eq!(mixed.rows.len(), 3);
    assert_eq!(mixed.rows[..2], preview.rows);
    for (row, (request, reference, matched, sequence, new_activity, muted, authored)) in
        mixed.rows.iter().zip([
            (
                &first,
                "acme/silent #12",
                4..11,
                Some(2),
                false,
                true,
                false,
            ),
            (&second, "acme/silent #11", 0..7, Some(1), true, true, false),
            (&mine, "acme/mine #3", 0..7, None, false, false, true),
        ])
    {
        assert_eq!(row.pull_request(), request.reference());
        let repository = row.reference().repository().unwrap();
        let number = row.reference().number().text();
        assert_eq!(
            format!(
                "{}{} {number}",
                repository.owner().text(),
                repository.name().text()
            ),
            reference
        );
        assert!(!row.reference().is_marked());
        assert_eq!(row.title().text(), request.title());
        assert_eq!(row.title().ranges(), [matched]);
        assert_eq!(row.new_activity(), new_activity);
        assert_eq!(row.muted(), muted);
        assert_eq!(row.viewer_authored(), authored);
        assert_eq!(row.target(), request.target());
        assert_eq!(
            row.sequence(),
            sequence.map(|n| Sequence::new(n, Some(2)).unwrap())
        );
        assert!(row.actor_lines().is_empty());
        assert!(row.status_line().is_none());
    }

    group.members = vec![member(&first, Some(2), 4..12)];
    assert!(preview_rows(&group, &tracked, &muted).rows.is_empty());
}

#[test]
fn headings_follow_category_or_count_then_activity_then_name() {
    let a = pull_request("acme", 1, "lee", "show", 20);
    let b = pull_request("Zed", 2, "lee", "show", 20);
    let c = pull_request("c", 3, "lee", "show", 30);
    let d = pull_request("d", 4, "lee", "show", 1);
    let extra = pull_request("d", 5, "lee", "hide", 2);
    let muted = pull_request("silent", 6, "lee", "show", 99);
    let team = pull_request("acme", 7, "lee", "show", 15);
    let items = [
        item(&team, TeamRequest, false),
        item(&d, Respond, true),
        item(&b, Review, true),
        item(&extra, Review, true),
        item(&muted, Approved, false),
        item(&c, Review, true),
        item(&a, Review, true),
    ];
    for (view, query, count, expected) in [
        (
            ForYou,
            "",
            None,
            vec![
                (Category(Respond), 1),
                (Category(Review), 4),
                (Category(Approved), 1),
                (Category(TeamRequest), 1),
            ],
        ),
        (
            ByRepository,
            "",
            None,
            vec![
                (Repository(repository("d")), 2),
                (Repository(repository("c")), 1),
                (Repository(repository("acme")), 1),
                (Repository(repository("Zed")), 1),
                (Repository(repository("silent")), 1),
                (Repository(repository("acme")), 1),
            ],
        ),
        (
            ByRepository,
            "show",
            Some(6),
            vec![
                (Repository(repository("c")), 1),
                (Repository(repository("acme")), 1),
                (Repository(repository("Zed")), 1),
                (Repository(repository("d")), 1),
                (Repository(repository("silent")), 1),
                (Repository(repository("acme")), 1),
            ],
        ),
    ] {
        let result = tree(&items, view, query);
        assert_eq!(result.match_count(), count);
        assert_eq!(
            result
                .to_do()
                .iter()
                .chain(result.watching())
                .map(|s| (s.key().clone(), s.count()))
                .collect::<Vec<_>>(),
            expected
        );
        for section in result.to_do().iter().chain(result.watching()) {
            assert_eq!(
                section.muted(),
                section.key() == &Repository(repository("silent"))
            );
            for row in section.entries().iter().flat_map(rows) {
                assert_eq!(
                    row.muted(),
                    view == ForYou && row.pull_request().number() == 6
                );
            }
        }
    }
}

fn change_and_reply() -> PullRequestSnapshot {
    pull_request("api", 1412, "sora", "Fix tokens", 100)
        .with_reviews(
            vec![],
            vec![opinion("zoe", "zoe", 2, ReviewVerdict::ChangesRequested)],
        )
        .with_comments(vec![review_thread("reply", "ann", 9, "later")], vec![])
}

#[test]
fn rows_fade_from_the_time_shown_in_the_summary() {
    let activity = change_and_reply();
    let review = pull_request("api", 2, "lee", "Fix", 100);
    let approved = pull_request("api", 3, "sora", "Fix", 100).with_reviews(
        vec![],
        vec![opinion("ann", "ann", 7, ReviewVerdict::Approved)],
    );
    let conflict = blocked(vec![Blocker::Conflict]);
    let checks = waiting(vec![WaitReason::ChecksRunning]);
    for (row, time) in [
        (item(&activity, Respond, true), 9),
        (item(&review, Review, true), 100),
        (item(&approved, Approved, true), 7),
        (
            DisplayItem {
                readiness: &conflict,
                ..item(&approved, Approved, true)
            },
            100,
        ),
        (
            DisplayItem {
                readiness: &checks,
                ..item(&approved, Approved, false)
            },
            100,
        ),
    ] {
        let result = tree(&[row], ForYou, "");
        assert_eq!(
            first(&result).fades_at(),
            Some(Timestamp::new(time + 30 * 86_400_000))
        );
    }
}

#[test]
fn rows_do_not_fade_when_disabled_new_or_in_search_results() {
    let request = change_and_reply();
    let row = item(&request, Respond, true);
    for (fading, new, query) in [
        (Fading::Off(FadeDays::MIN), false, ""),
        (Fading::default(), true, ""),
        (Fading::default(), false, "Fix"),
    ] {
        let result = tree_with_options(
            &[DisplayItem {
                has_new_activity: new,
                ..row.clone()
            }],
            ForYou,
            query,
            &SeriesProgressIndex::default(),
            fading,
        );
        assert_eq!(first(&result).fades_at(), None);
    }
}

#[test]
fn summary_keeps_the_change_request_but_dates_the_newer_reply() {
    let result = tree(&[item(&change_and_reply(), Respond, true)], ForYou, "");
    let summary = first(&result).summary().unwrap();
    assert_eq!(summary.signal(), &RowSignal::ChangesRequested);
    assert_eq!(summary.lead().unwrap().0, actor("zoe"));
    assert_eq!(summary.others(), 1);
    assert_eq!(summary.time(), Timestamp::new(9));
    assert_eq!(summary.target(), &target("zoe"));
}

#[test]
fn summary_uses_the_newest_reply() {
    let request = pull_request("api", 1, "sora", "Fix", 100).with_comments(
        vec![
            review_thread("older", "ann", 5, ""),
            review_thread("newer", "ben", 8, ""),
        ],
        vec![],
    );
    let result = tree(&[item(&request, Respond, true)], ForYou, "");
    let summary = first(&result).summary().unwrap();
    assert_eq!(
        summary.signal(),
        &RowSignal::Replied {
            unanswered_comments: 1
        }
    );
    assert_eq!(summary.lead().unwrap().0, actor("ben"));
    assert_eq!(summary.others(), 1);
    assert_eq!(summary.time(), Timestamp::new(8));
    assert_eq!(summary.target(), &target("newer"));
}

#[test]
fn summary_of_an_approved_row_is_its_status() {
    let request = pull_request("api", 1, "sora", "Fix", 100).with_reviews(
        vec![],
        [("ann", 1), ("zoe", 9), ("ben", 9)]
            .map(|(name, time)| opinion(name, name, time, ReviewVerdict::Approved))
            .into(),
    );
    let failed = FailedChecks::new(vec![
        FailedCheck::new("lint".into(), target("lint")).unwrap(),
    ])
    .unwrap();
    for readiness in [
        READY,
        blocked(vec![Blocker::Conflict, Blocker::FailedChecks(failed)]),
        waiting(vec![WaitReason::ChecksRunning]),
    ] {
        let result = tree(
            &[DisplayItem {
                readiness: &readiness,
                ..item(
                    &request,
                    Approved,
                    !matches!(readiness, MergeReadiness::Waiting(_)),
                )
            }],
            ForYou,
            "ben",
        );
        let row = first(&result);
        let summary = row.summary().unwrap();
        let ready = readiness == READY;
        assert!(summary.blockers().is_empty());
        assert_eq!(summary.signal(), &RowSignal::Status(readiness));
        assert_eq!(
            summary.lead().map(|a| a.0.clone()),
            ready.then(|| actor("ben"))
        );
        assert_eq!(summary.others(), if ready { 2 } else { 0 });
        assert_eq!(summary.time(), Timestamp::new(if ready { 9 } else { 100 }));
        assert_eq!(summary.target(), row.status_line().unwrap().target());
        assert_eq!(row.details_matched(), !ready);
    }
}

#[test]
fn summary_of_a_blocked_row_without_approval_names_nobody() {
    let request = pull_request("api", 1, "sora", "Fix", 100);
    let readiness = blocked(vec![Blocker::Conflict]);
    let result = tree(
        &[DisplayItem {
            readiness: &readiness,
            ..item(&request, Respond, true)
        }],
        ForYou,
        "",
    );
    let summary = first(&result).summary().unwrap();
    assert_eq!(summary.signal(), &RowSignal::Status(readiness));
    assert_eq!(summary.lead(), None);
    assert_eq!(summary.others(), 0);
    assert_eq!(summary.time(), Timestamp::new(100));
    assert_eq!(summary.target(), request.target());
}

#[test]
fn summary_of_a_request_names_the_author() {
    let request = pull_request("api", 1, "lee", "Fix", 100);
    for (category, from) in [(Review, Me), (TeamRequest, Team)] {
        let result = tree(
            &[item(&request, category, category == Review)],
            ForYou,
            "lee",
        );
        let summary = first(&result).summary().unwrap();
        assert_eq!(summary.signal(), &RowSignal::ReviewRequested(from));
        assert_eq!(summary.lead().unwrap().0, actor("lee"));
        assert_eq!(
            summary.lead().unwrap().1.ranges(),
            std::slice::from_ref(&(0..3))
        );
        assert_eq!(summary.others(), 0);
        assert_eq!(summary.time(), request.updated_at());
        assert_eq!(summary.target(), request.target());
    }
}

#[test]
fn details_matched_only_for_text_the_closed_row_hides() {
    let request = change_and_reply();
    for (view, query, matched) in [
        (ForYou, "1412", true),
        (ForYou, "ann", true),
        (ForYou, "zoe", false),
        (ForYou, "tokens", false),
        (ForYou, "i", false),
        (ForYou, "zoe 1412", false),
        (ForYou, "", false),
        (ByRepository, "acme", false),
    ] {
        let result = tree(&[item(&request, Respond, true)], view, query);
        assert_eq!(first(&result).details_matched(), matched, "{query}");
    }
}

#[test]
fn unanswered_lines_keep_the_review_target_even_when_a_comment_is_newer() {
    let request = pull_request("mine", 1, "sora", "Fix", 100)
        .with_reviews(
            vec![],
            vec![
                opinion("zoe", "zoe", 2, ReviewVerdict::ChangesRequested),
                opinion("pat", "pat", 9, ReviewVerdict::Approved),
            ],
        )
        .with_comments(
            vec![
                review_thread("comment-8", "zoe", 8, "later"),
                review_thread("comment-5", "ben", 5, ""),
                review_thread("comment-5", "ann", 5, "latest"),
                review_thread("comment-1", "ann", 1, "old"),
            ],
            vec![],
        );
    let mut entry = item(&request, Respond, true);
    entry.has_new_activity = true;
    let items = [entry];
    let result = tree(&items, ForYou, "");
    let row = first(&result);
    assert!(row.new_activity() && row.viewer_authored());
    assert_eq!(row.target(), request.target());
    assert_eq!(row.activity_time(), Some(Timestamp::new(8)));
    assert!(row.status_line().is_none());
    let lines = row.actor_lines();
    assert_eq!(lines.len(), 3);
    let by = |name: &str| (actor(name), MarkedText::plain(name.into()));
    for (line, (activity, time, path)) in lines.iter().zip([
        (ActorActivity::ChangesRequested { by: by("zoe") }, 8, "zoe"),
        (
            ActorActivity::Replied {
                by: by("ann"),
                unanswered_comments: 2,
                excerpt: Some(Excerpt::new("latest")),
            },
            5,
            "comment-5",
        ),
        (
            ActorActivity::Replied {
                by: by("ben"),
                unanswered_comments: 1,
                excerpt: None,
            },
            5,
            "comment-5",
        ),
    ]) {
        assert_eq!(line.activity(), &activity);
        assert_eq!(line.time().millis(), time);
        assert_eq!(line.target(), &target(path));
    }
    for query in ["pat", "sora", "latest"] {
        assert_eq!(tree(&items, ForYou, query).match_count(), Some(0));
    }
}

#[test]
fn change_requests_set_activity_with_or_without_an_earlier_comment() {
    let other = pull_request("mine", 2, "sora", "Other", 100)
        .with_comments(vec![review_thread("comment-5", "ann", 5, "reply")], vec![]);
    for comments in [vec![review_thread("comment-2", "zoe", 2, "early")], vec![]] {
        let request = pull_request("mine", 1, "sora", "Fix", 20)
            .with_comments(comments, vec![])
            .with_reviews(
                vec![],
                vec![opinion("zoe", "zoe", 8, ReviewVerdict::ChangesRequested)],
            );
        let result = tree(
            &[item(&other, Respond, true), item(&request, Respond, true)],
            ForYou,
            "",
        );
        assert_eq!(order(&result), [vec![1], vec![2]]);
        let row = first(&result);
        let [line] = row.actor_lines() else { panic!() };
        assert!(matches!(
            line.activity(),
            ActorActivity::ChangesRequested { .. }
        ));
        assert_eq!(line.time(), Timestamp::new(8));
        assert_eq!(row.activity_time(), Some(Timestamp::new(8)));
    }
}

#[test]
fn enabled_bots_get_change_request_and_approval_lines() {
    let bot = actor("ci[bot]");
    let by = (bot.clone(), MarkedText::plain("ci[bot]".into()));
    for (category, verdict, activity) in [
        (
            Respond,
            ReviewVerdict::ChangesRequested,
            ActorActivity::ChangesRequested { by: by.clone() },
        ),
        (
            Approved,
            ReviewVerdict::Approved,
            ActorActivity::Approved { by: vec![by] },
        ),
    ] {
        let opinion = opinion("ci", "ci[bot]", 8, verdict);
        let request =
            pull_request("mine", 1, "sora", "Fix", 10).with_reviews(vec![], vec![opinion]);
        let result = tree(&[item(&request, category, true)], ForYou, "");
        let [line] = first(&result).actor_lines() else {
            panic!()
        };
        assert_eq!(line.actors()[0].0, bot);
        assert_eq!(line.activity(), &activity);
    }
}

#[test]
fn waiting_approval_is_watched_without_a_muted_mark() {
    let request = pull_request("mine", 1, "sora", "Fix", 10).with_reviews(
        vec![],
        vec![opinion("ann", "ann", 8, ReviewVerdict::Approved)],
    );
    let waiting = waiting(vec![WaitReason::ChecksRunning]);
    let items = [DisplayItem {
        readiness: &waiting,
        ..item(&request, Approved, false)
    }];
    for view in [ForYou, ByRepository] {
        let result = tree(&items, view, "");
        let row = first(&result);
        assert!(result.to_do().is_empty());
        assert!(!row.muted() && !result.watching()[0].muted());
        let status = row.status_line().unwrap();
        assert_eq!(status.readiness(), &waiting);
        assert_eq!(status.target(), request.target());
        assert_eq!(result.watching()[0].count(), 1);
    }
}

#[test]
fn reference_match_across_the_slash_marks_both_parts() {
    let request = pull_request("api", 1412, "lee", "Fix", 12);
    let result = tree(&[item(&request, Review, true)], ForYou, "me/ap");
    let row = first(&result);
    let repository = row.reference().repository().unwrap();
    assert_eq!(repository.owner().ranges(), std::slice::from_ref(&(2..5)));
    assert_eq!(repository.name().ranges(), std::slice::from_ref(&(0..2)));
    assert!(row.details_matched());
}

#[test]
fn request_lines_and_reference_highlights() {
    let request = pull_request("api", 1412, "lee", "Fix", 12);
    for (category, who) in [(Review, Me), (TeamRequest, Team)] {
        for view in [ForYou, ByRepository] {
            let result = tree(
                &[item(&request, category, category == Review)],
                view,
                "API #14 LeE",
            );
            let row = first(&result);
            assert!(!row.viewer_authored() && !row.new_activity());
            assert_eq!(row.status_line().unwrap().readiness(), &READY);
            assert!(row.sequence().is_none());
            let reference = row.reference();
            assert_eq!(reference.number().text(), "#1412");
            assert_eq!(reference.number().ranges(), std::slice::from_ref(&(0..3)));
            match view {
                ForYou => {
                    let repository = reference.repository().unwrap();
                    assert_eq!(repository.owner().text(), "acme/");
                    assert!(repository.owner().ranges().is_empty());
                    assert_eq!(repository.name().text(), "api");
                    assert_eq!(repository.name().ranges(), std::slice::from_ref(&(0..3)));
                }
                ByRepository => assert!(reference.repository().is_none()),
            }
            let [line] = row.actor_lines() else { panic!() };
            assert_eq!(line.actors()[0].0, actor("lee"));
            assert_eq!(line.actors()[0].1.ranges(), std::slice::from_ref(&(0..3)));
            assert!(
                matches!(line.activity(), ActorActivity::ReviewRequested { from, .. } if *from == who)
            );
            assert_eq!(line.time(), request.updated_at());
            assert_eq!(line.target(), request.target());
        }
    }
}

#[test]
fn shared_approval_line_and_status_targets() {
    let request = pull_request("mine", 1, "sora", "Fix", 50).with_reviews(
        vec![],
        ["ann", "zoe", "ben"]
            .map(|name| {
                opinion(
                    name,
                    name,
                    if name == "ann" { 1 } else { 9 },
                    ReviewVerdict::Approved,
                )
            })
            .into(),
    );
    let failed = Blocker::FailedChecks(
        FailedChecks::new(
            ["first", "second"]
                .map(|name| FailedCheck::new(name.into(), target(name)).unwrap())
                .into(),
        )
        .unwrap(),
    );
    for (readiness, expected) in [
        (READY, request.target().clone()),
        (blocked(vec![Blocker::Conflict]), request.target().clone()),
        (blocked(vec![Blocker::Conflict, failed]), target("first")),
    ] {
        let result = tree(
            &[DisplayItem {
                readiness: &readiness,
                ..item(&request, Approved, true)
            }],
            ForYou,
            "ANN zo",
        );
        let row = first(&result);
        let [line] = row.actor_lines() else { panic!() };
        assert_eq!(
            line.actors()
                .iter()
                .map(|(_, name)| name.text())
                .collect::<Vec<_>>(),
            ["ben", "zoe", "ann"]
        );
        assert!(line.actors()[0].1.ranges().is_empty());
        assert_eq!(line.actors()[1].1.ranges(), std::slice::from_ref(&(0..2)));
        assert!(matches!(line.activity(), ActorActivity::Approved { .. }));
        assert_eq!(line.target(), &target("ben"));
        assert_eq!(row.activity_time(), Some(Timestamp::new(9)));
        let status = row.status_line().unwrap();
        assert_eq!(status.readiness(), &readiness);
        assert_eq!(status.target(), &expected);
    }
}

#[test]
fn groups_use_the_series_progress_for_the_visible_authors() {
    let mine = pull_request("api", 1, "sora", "P-1 2/3 First", 10);
    let next = pull_request("api", 2, "sora", "P-1 3/3 Second", 10);
    let other = pull_request("api", 3, "lee", "P-1 Third", 10).with_reviews(vec![Me], vec![]);
    let last = pull_request("api", 4, "lee", "P-1 Fourth", 10).with_reviews(vec![Me], vec![]);
    let merged = SeriesProgress::new(ProgressKind::Merged, 1, 3).unwrap();
    let reviewed = SeriesProgress::new(ProgressKind::Reviewed, 0, 2).unwrap();

    let authored = [item(&mine, Approved, true), item(&next, Approved, true)];
    let reviewing = [item(&other, Review, true), item(&last, Review, true)];
    let mixed = [item(&mine, Approved, true), item(&other, Review, true)];
    for (items, query, expected) in [
        (&authored, "", Some(merged)),
        (&reviewing, "", Some(reviewed)),
        (&reviewing, "Third", Some(reviewed)),
        (&mixed, "", None),
        (
            &mixed,
            "Third",
            Some(SeriesProgress::new(ProgressKind::Reviewed, 0, 1).unwrap()),
        ),
    ] {
        let requests = items.iter().map(|item| item.pull_request.clone()).collect();
        let snapshot = Snapshot::new(Timestamp::new(20), viewer("sora"), requests).unwrap();
        let progress = series_progress(&patterns(), &snapshot);
        let result = tree_with_options(items, ByRepository, query, &progress, Fading::default());
        let [Entry::Group(group)] = result.to_do()[0].entries() else {
            panic!("Expected one group")
        };
        assert_eq!(group.rows().len(), if query.is_empty() { 2 } else { 1 });
        assert_eq!(group.progress(), expected);
    }
}

#[test]
fn groups_are_local_to_sections_and_search_preserves_membership() {
    let a = pull_request("a", 1, "lee", "P-1 1/2  Café", 10);
    let b = pull_request("b", 2, "lee", "P-1 2/2 Other", 30);
    let c = pull_request("b", 3, "lee", "Café", 20);
    let d = pull_request("b", 4, "lee", "P-1 1/2 Team", 40);
    let items = [
        item(&a, Review, true),
        item(&b, Review, true),
        item(&c, Review, true),
        item(&d, TeamRequest, false),
    ];
    let all = tree(&items, ForYou, "  ");
    assert_eq!(order(&all), [vec![2, 1], vec![3]]);
    assert!(all.to_do()[0].collapsed());
    assert!(!all.watching()[0].collapsed());
    let Entry::Group(group) = &all.to_do()[0].entries()[0] else {
        panic!()
    };
    assert!(group.collapsed());
    assert_eq!(group.key().name(), "P-1");
    assert_eq!(group.progress(), None);
    let Entry::Row(single) = &all.watching()[0].entries()[0] else {
        panic!()
    };
    assert_eq!(single.title().text(), "P-1 1/2 Team");
    assert_eq!(single.sequence().unwrap().position(), 1);
    let repos = tree(&items, ByRepository, "");
    assert_eq!(order(&repos), [vec![2], vec![3]]);
    assert!(matches!(&repos.to_do()[0].entries()[0], Entry::Row(_)));
    assert!(matches!(repos.to_do()[1].entries(), [Entry::Row(_)]));

    for (query, expected) in [
        ("cAFÉ", vec![vec![3], vec![1]]),
        ("P-1 CAFÉ", vec![vec![1]]),
        ("P-1 other", vec![vec![2]]),
        ("#3", vec![vec![3]]),
        ("other café", vec![]),
    ] {
        let result = tree(&items, ForYou, query);
        assert_eq!(result.match_count(), Some(expected.len() as u32));
        if expected.is_empty() {
            assert!(result.to_do().is_empty());
            continue;
        }
        let [section] = result.to_do() else { panic!() };
        assert!(!section.collapsed());
        assert_eq!(section.count(), expected.len() as u32);
        assert_eq!(order(&result), expected);
        for entry in section.entries() {
            match entry {
                Entry::Group(group) => {
                    assert!(!group.collapsed());
                    assert_eq!(group.shared_repository(), None);
                    let [row] = group.rows() else { panic!() };
                    if row.pull_request().number() == 1 {
                        assert_eq!(row.title().text(), "Café");
                        assert_eq!(row.title().ranges(), std::slice::from_ref(&(0..5)));
                    }
                }
                Entry::Row(row) => assert_eq!(row.pull_request().number(), 3),
            }
        }
    }
}

#[test]
fn search_counts_group_members_and_preserves_repository_collapse_state() {
    let a = pull_request("api", 1, "lee", "P-1 Fix", 10);
    let b = pull_request("api", 2, "lee", "P-1 Other", 20);
    let items = [item(&a, Review, true), item(&b, Review, true)];
    for query in ["", "Other"] {
        let result = tree(&items, ForYou, query);
        let [Entry::Group(group)] = result.to_do()[0].entries() else {
            panic!()
        };
        assert_eq!(group.shared_repository(), Some(&repository("api")));
    }
    for (query, collapsed, matches) in [("", true, None), ("P-1", false, Some(2)), ("", true, None)]
    {
        let result = tree(&items, ByRepository, query);
        let [section] = result.to_do() else { panic!() };
        let [Entry::Group(group)] = section.entries() else {
            panic!()
        };
        assert_eq!(group.shared_repository(), None);
        assert_eq!(section.collapsed(), collapsed);
        assert_eq!(group.collapsed(), collapsed);
        assert_eq!(section.count(), 2);
        assert_eq!(result.match_count(), matches);
    }
}

#[test]
fn sequence_and_activity_use_only_shown_rows() {
    let requests = [
        (1, "P-1 1/3 keep", 50, Review),
        (2, "P-1 2/3 keep", 10, Review),
        (3, "P-1 2/3 keep", 20, Review),
        (4, "P-1 keep", 90, TeamRequest),
        (5, "P-1 keep", 80, Review),
        (6, "P-2 keep", 120, TeamRequest),
        (7, "P-2 hide", 1, Review),
        (8, "keep", 110, TeamRequest),
        (9, "keep", 60, Review),
        (10, "keep", 60, Review),
        (11, "P-1 2/3 keep", 20, Review),
        (12, "P-3 keep", 100, TeamRequest),
        (13, "P-3 keep", 70, TeamRequest),
    ]
    .map(|(n, title, time, category)| (pull_request("api", n, "lee", title, time), category));
    let items: Vec<_> = requests
        .iter()
        .rev()
        .map(|(p, c)| item(p, *c, *c == Review))
        .collect();
    for query in ["", "keep"] {
        let result = tree(&items, ByRepository, query);
        let mut expected = vec![vec![3, 11, 2, 1, 5], vec![9], vec![10]];
        if query.is_empty() {
            expected.push(vec![7]);
        }
        assert_eq!(order(&result), expected);
        assert_eq!(
            result.watching()[0]
                .entries()
                .iter()
                .flat_map(rows)
                .map(|r| r.pull_request().number())
                .collect::<Vec<_>>(),
            [6, 8, 12, 13, 4]
        );
    }
}

#[test]
fn group_titles_keep_original_byte_boundaries_and_join_adjacent_marks() {
    let other = pull_request("api", 2, "lee", "P-1 other", 1);
    for (title, query, text, highlight) in [
        ("  éP-1猫  ", "é 猫", "é猫", 0..5),
        ("  éP-1猫  ", "ép-1猫", "é猫", 0..5),
        ("ab P-1   café  ", "fé", "ab café", 5..8),
        ("abP-1  café", "café", "ab  café", 4..9),
        ("P-1 1/2", "1/2", "P-1 1/2", 4..7),
        ("  猫 P-1  ", "猫", "猫", 0..3),
        ("P-1 1/2 banana", "ana", "banana", 1..6),
    ] {
        let request = pull_request("api", 1, "lee", title, 20);
        let result = tree(
            &[item(&request, Review, true), item(&other, Review, true)],
            ForYou,
            query,
        );
        let marked = first(&result).title();
        assert_eq!(marked.text(), text);
        assert_eq!(marked.ranges(), std::slice::from_ref(&highlight));
    }
}

#[test]
fn approval_times_override_update_times_only_when_present() {
    let requests =
        [(1, 100, Some(3)), (2, 20, Some(10)), (3, 7, None)].map(|(number, updated, time)| {
            let opinions = time
                .map(|t| opinion("sam", "sam", t, ReviewVerdict::Approved))
                .into_iter()
                .collect();
            pull_request("mine", number, "sora", "Fix", updated).with_reviews(vec![], opinions)
        });
    let items = requests
        .each_ref()
        .map(|request| item(request, Approved, true));
    for view in [ForYou, ByRepository] {
        let result = tree(&items, view, "");
        assert_eq!(order(&result), [vec![2], vec![3], vec![1]]);
        let fallback = &rows(&result.to_do()[0].entries()[1])[0];
        assert!(fallback.actor_lines().is_empty());
        assert_eq!(fallback.activity_time(), None);
    }
}

#[derive(Debug)]
struct DisplayCase {
    snapshot: Snapshot,
    readiness: Vec<MergeReadiness>,
    bots: KnownBots,
    muted: MutedRepositories,
    patterns: Vec<PatternRule>,
    view: View,
}

fn display_case() -> impl Strategy<Value = DisplayCase> {
    (
        strategies::snapshot(),
        proptest::collection::vec(strategies::readiness(), 4),
        strategies::known_bots(),
        strategies::muted(),
        any::<bool>(),
        proptest::sample::select(vec![ForYou, ByRepository]),
    )
        .prop_map(
            |(snapshot, readiness, bots, muted, enabled, view)| DisplayCase {
                snapshot,
                readiness,
                bots,
                muted,
                patterns: if enabled { patterns().to_vec() } else { vec![] },
                view,
            },
        )
}

impl DisplayCase {
    fn build(
        &self,
        query: &str,
        fading: Fading,
    ) -> (BTreeMap<&PullRequestRef, Attention>, DisplayTree) {
        let evaluated =
            strategies::evaluated(&self.snapshot, &self.bots, &self.muted, &self.readiness);
        let items: BTreeMap<_, _> = evaluated
            .iter()
            .filter_map(|item| {
                let pr = item.pull_request;
                Some((
                    pr.reference(),
                    DisplayItem {
                        pull_request: pr,
                        attention: item.attention.clone()?,
                        readiness: &item.readiness,
                        has_new_activity: false,
                    },
                ))
            })
            .collect();
        let tree = build(&DisplayInput {
            items: &items,
            viewer: self.snapshot.viewer(),
            bots: &self.bots,
            patterns: &self.patterns,
            progress: &SeriesProgressIndex::default(),
            muted: &self.muted,
            collapse: &CollapseState::default(),
            view: self.view,
            fading,
            query: &SearchQuery::parse(query),
        });
        let input = items
            .into_iter()
            .map(|(r, item)| (r, item.attention))
            .collect();
        (input, tree)
    }
}

fn row_references(tree: &DisplayTree) -> Vec<&PullRequestRef> {
    tree.to_do()
        .iter()
        .chain(tree.watching())
        .flat_map(|section| section.entries())
        .flat_map(rows)
        .map(Row::pull_request)
        .collect()
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn fading_preserves_sections_order_and_counts(case in display_case(), days in FadeDays::MIN.value()..=FadeDays::MAX.value()) {
        let days = FadeDays::new(days).unwrap();
        let (_, on) = case.build("", Fading::On(days));
        let (_, off) = case.build("", Fading::Off(days));
        for (a, b) in [(on.to_do(), off.to_do()), (on.watching(), off.watching())] {
            prop_assert_eq!(a.len(), b.len());
            for (left, right) in a.iter().zip(b) {
                prop_assert_eq!(left.key(), right.key());
                prop_assert_eq!(left.count(), right.count());
                prop_assert_eq!(left.entries().len(), right.entries().len());
                for (first, second) in left.entries().iter().zip(right.entries()) {
                    let refs = rows(first).iter().map(Row::pull_request);
                    prop_assert!(refs.eq(rows(second).iter().map(Row::pull_request)));
                }
            }
        }
    }

    #[test]
    fn the_display_tree_keeps_its_structure(
        case in display_case(),
        query in proptest::sample::select(vec!["", "p-1", "fix", "ken", "#1", "acme/api", "a"]),
    ) {
        let (input, tree) = case.build(query, Fading::default());
        let mut shown = BTreeSet::new();
        let time = |row: &Row| row.activity_time()
            .unwrap_or_else(|| case.snapshot.pull_requests()[row.pull_request()].updated_at());
        let newest = |entry: &Entry| rows(entry).iter().map(time).max().unwrap();

        for (sections, counted) in [(tree.to_do(), true), (tree.watching(), false)] {
            let mut repositories = Vec::new();
            for section in sections {
                let entries = section.entries();
                let count = entries.iter().flat_map(rows).count();
                prop_assert!(count > 0);
                prop_assert_eq!(section.count() as usize, count);
                prop_assert!(entries.iter().map(newest).map(Reverse).is_sorted());
                if let Repository(repo) = section.key() {
                    let latest = entries.iter().map(newest).max().unwrap();
                    repositories.push((Reverse(count), Reverse(latest), repo.alphabetical_key()));
                }

                let mut keys = BTreeSet::new();
                for entry in entries {
                    if let Entry::Group(group) = entry {
                        if query.is_empty() {
                            prop_assert!(group.rows().len() >= 2);
                            prop_assert!(keys.insert(group.key().clone()));
                        }
                        let order = group.rows().iter().map(|row| {
                            Reverse((row.sequence().map(|s| s.position()), time(row)))
                        });
                        prop_assert!(order.is_sorted());
                    }

                    for row in rows(entry) {
                        let reference = row.pull_request();
                        prop_assert!(shown.insert(reference));
                        let attention = &input[reference];
                        prop_assert_eq!(attention.counted(), counted);
                        let expected = match case.view {
                            ForYou => Category(attention.category()),
                            ByRepository => Repository(reference.repository().clone()),
                        };
                        prop_assert_eq!(section.key(), &expected);
                        prop_assert!(!row.title().text().is_empty());
                        let repository = row.reference().repository().into_iter().flat_map(|r| [r.owner(), r.name()]);
                        for text in [row.title(), row.reference().number()].into_iter().chain(repository) {
                            let rebuilt = MarkedText::new(text.text().into(), text.ranges().to_vec());
                            prop_assert_eq!(rebuilt.as_ref(), Ok(text));
                        }

                        let title = case.snapshot.pull_requests()[reference].title();
                        let key = apply_patterns(&case.patterns, title).map(|m| m.key);
                        if let Entry::Group(group) = entry {
                            prop_assert_eq!(key.as_ref(), Some(group.key()));
                        } else if query.is_empty() && let Some(key) = key {
                            prop_assert!(keys.insert(key));
                        }
                    }
                }
            }
            match case.view {
                ForYou => prop_assert!(sections.windows(2).all(|w| w[0].key() < w[1].key())),
                ByRepository => prop_assert!(repositories.is_sorted()),
            }
        }
        if query.is_empty() {
            prop_assert!(shown.iter().eq(input.keys()));
            prop_assert_eq!(tree.match_count(), None);
        } else {
            prop_assert_eq!(tree.match_count(), Some(shown.len() as u32));
        }
    }

    #[test]
    fn the_match_count_is_the_number_of_rows(
        case in display_case(),
        query in prop_oneof![strategies::word(), strategies::word().prop_filter("short word", |s| s.chars().count() == 1)],
    ) {
        let (input, tree) = case.build(&query, Fading::default());
        let shown = row_references(&tree);
        prop_assert_eq!(tree.match_count(), Some(shown.len() as u32));
        prop_assert!(shown.iter().all(|reference| input.contains_key(reference)));
    }
}

#[test]
fn early_blockers_show_without_actors_and_open_the_check() {
    use pr_nudger_domain::pull_request::{CheckRollup, MergeState};
    let pr = with_checks(
        "sora",
        false,
        MergeState::Dirty,
        CheckRollup::Failing(check_failure()),
    );
    let readiness = blocked(vec![Blocker::Conflict]);
    let row = DisplayItem {
        readiness: &readiness,
        ..item(&pr, Respond, true)
    };
    let result = tree(&[row], ForYou, "fix");
    assert_eq!(result.to_do().len(), 1);
    assert!(result.watching().is_empty());
    let shown = first(&result);
    assert!(shown.actor_lines().is_empty());
    assert_eq!(shown.activity_time(), None);
    let status = shown.status_line().unwrap();
    assert_eq!(
        status.readiness(),
        &blocked(vec![
            Blocker::Conflict,
            Blocker::FailedChecks(check_failure())
        ])
    );
    assert_eq!(status.target(), &target("lint"));
    let pr = pr.with_comments(vec![], vec![comment("c", "ann", 5, "reply")]);
    let result = tree(&[item(&pr, Respond, true)], ForYou, "ann");
    let shown = first(&result);
    assert_eq!(shown.status_line().unwrap().target(), &target("lint"));
    assert_eq!(
        shown.summary().unwrap().blockers(),
        &[Blocker::FailedChecks(check_failure())]
    );
    assert_eq!(shown.summary().unwrap().target(), &target("c"));
    assert!(matches!(
        shown.summary().unwrap().signal(),
        RowSignal::Replied { .. }
    ));
}

#[test]
fn counted_review_is_separate_from_team_waiting_and_muted_rows() {
    let review = pull_request("api", 1, "lee", "retry", 1);
    let team = pull_request("api", 2, "lee", "retry", 5);
    let approved = pull_request("api", 3, "sora", "retry", 3).with_reviews(
        vec![],
        vec![opinion("ann", "ann", 3, ReviewVerdict::Approved)],
    );
    let muted = pull_request("silent", 4, "lee", "retry", 4);
    let waiting = waiting(vec![WaitReason::ChecksRunning]);
    let items = [
        item(&review, Review, true),
        DisplayItem {
            has_new_activity: true,
            ..item(&team, TeamRequest, false)
        },
        DisplayItem {
            readiness: &waiting,
            ..item(&approved, Approved, false)
        },
        DisplayItem {
            attention: Attention::new(Review, Counted::No, Muted::Yes).unwrap(),
            ..item(&muted, Review, false)
        },
    ];
    for view in [ForYou, ByRepository] {
        let result = tree(&items, view, "retry");
        assert_eq!(result.match_count(), Some(4));
        assert_eq!(order(&result), [vec![1]]);
        let watched: Vec<_> = result
            .watching()
            .iter()
            .flat_map(|s| s.entries())
            .flat_map(rows)
            .map(|row| row.pull_request().number())
            .collect();
        assert_eq!(watched, if view == ForYou { [4, 3, 2] } else { [2, 3, 4] });
        assert!(result.watching_has_new_activity());
        assert!(!tree(&items, view, "#1").watching_has_new_activity());
    }
}

#[test]
fn watching_orders_follow_up_by_category_and_replies_by_latest_time() {
    let pr = pull_request("api", 1, "ken", "Fix", 10).with_comments(
        vec![
            participated_thread("latest", "ken", 9),
            participated_thread("middle", "ann", 5),
            participated_thread("first", "ken", 2),
        ],
        vec![],
    );
    let others = [TeamRequest, Approved, Review, Respond].map(|category| {
        (
            pull_request("silent", category as u32 + 2, "lee", "Other", 1),
            category,
        )
    });
    let mut items: Vec<_> = others
        .iter()
        .map(|(pr, category)| item(pr, *category, false))
        .collect();
    items.push(DisplayItem {
        has_new_activity: true,
        ..item(&pr, ReviewFollowUp, false)
    });
    let result = tree(&items, ForYou, "");
    assert_eq!(
        result
            .watching()
            .iter()
            .map(|s| s.key().clone())
            .collect::<Vec<_>>(),
        [Respond, Review, Approved, ReviewFollowUp, TeamRequest].map(Category)
    );
    let row = &rows(&result.watching()[3].entries()[0])[0];
    assert!(result.watching_has_new_activity() && row.new_activity());
    assert_eq!(row.actor_lines().len(), 2);
    for (line, (name, count, id, time)) in row
        .actor_lines()
        .iter()
        .zip([("ken", 2, "latest", 9), ("ann", 1, "middle", 5)])
    {
        assert_eq!(
            line.activity(),
            &ActorActivity::Replied {
                by: (actor(name), MarkedText::plain(name.into())),
                unanswered_comments: count,
                excerpt: Some(Excerpt::new(id))
            }
        );
        assert_eq!(line.target(), &target(id));
        assert_eq!(line.time(), Timestamp::new(time));
    }
}

#[test]
fn duplicate_shown_titles_make_reference_matches_visible_only_in_scope() {
    let a = pull_request("api", 11, "lee", "P-1 1/2 Fix tokens", 1);
    let b = pull_request("api", 12, "lee", "P-1 2/2 Other", 2);
    let c = change_and_reply();
    let items = [
        item(&a, Review, true),
        item(&b, Review, true),
        item(&c, Respond, true),
    ];
    for view in [ForYou, ByRepository] {
        let result = tree(&items, view, "api");
        for row in result
            .to_do()
            .iter()
            .flat_map(|s| s.entries())
            .flat_map(rows)
        {
            assert_eq!(row.show_reference(), row.title().text() == "Fix tokens");
            if view == ForYou {
                assert_eq!(row.details_matched(), row.title().text() == "Other");
            }
        }
        assert!(!first(&tree(&items, view, "#1")).details_matched());
        assert!(first(&tree(&items, view, "#1412")).details_matched());
    }
    let other = pull_request("web", 11, "ann", "Fix tokens", 1);
    let across = [item(&other, Review, true), item(&c, Respond, true)];
    assert!(!first(&tree(&across, ForYou, "#1 ann")).details_matched());
    assert!(first(&tree(&across, ByRepository, "#1")).details_matched());
    let tabs = [item(&other, TeamRequest, false), item(&c, Respond, true)];
    assert!(first(&tree(&tabs, ForYou, "#1")).details_matched());
}

#[test]
fn standing_approval_limits_activity_status_to_evaluated_blockers() {
    use pr_nudger_domain::pull_request::{CheckRollup, MergeState};
    let pr = with_checks(
        "sora",
        false,
        MergeState::Unstable,
        CheckRollup::Failing(check_failure()),
    )
    .with_reviews(
        vec![],
        vec![opinion("pat", "pat", 2, ReviewVerdict::Approved)],
    )
    .with_comments(vec![], vec![comment("c", "ann", 5, "reply")]);
    for readiness in [
        blocked(vec![Blocker::BehindBase]),
        READY,
        waiting(vec![WaitReason::ChecksRunning]),
    ] {
        let result = tree(
            &[DisplayItem {
                readiness: &readiness,
                ..item(&pr, Respond, true)
            }],
            ForYou,
            "",
        );
        let row = first(&result);
        assert_eq!(
            row.status_line().map(|s| s.readiness()),
            matches!(readiness, MergeReadiness::Blocked(_)).then_some(&readiness)
        );
        assert_eq!(row.summary().unwrap().target(), &target("c"));
    }
}

#[test]
fn review_requests_keep_the_author_and_target_for_every_readiness() {
    let pr = pull_request("api", 11, "lee", "Fix", 1);
    for category in [Review, TeamRequest] {
        for readiness in [
            blocked(vec![Blocker::FailedChecks(check_failure())]),
            READY,
            waiting(vec![WaitReason::Draft]),
        ] {
            let result = tree(
                &[DisplayItem {
                    readiness: &readiness,
                    ..item(&pr, category, category == Review)
                }],
                ForYou,
                "",
            );
            let row = first(&result);
            assert_eq!(row.status_line().unwrap().readiness(), &readiness);
            let summary = row.summary().unwrap();
            assert!(matches!(summary.signal(), RowSignal::ReviewRequested(_)));
            assert_eq!(summary.target(), pr.target());
            assert!(summary.blockers().is_empty());
            assert_eq!(summary.lead().unwrap().0, actor("lee"));
        }
    }
}
