mod strategies;

use grn_domain::{
    attention::{
        Attention,
        AttentionCategory::{self, *},
        Counted, Muted, MutedRepositories,
    },
    display::{
        ActorActivity, DisplayInput, DisplayItem, DisplayTree, Emphasis::*, Entry, Row, build,
        preview_rows,
    },
    grouping::{GroupKey, PatternKind, PatternRule, PreviewGroup, PreviewMember, Sequence},
    identity::{
        Account, Actor, ActorKind, Host, KnownBots, Login, PullRequestRef, RepositoryName, Viewer,
    },
    marked_text::MarkedText,
    merge_readiness::{Blocker, Blockers, MergeReadiness, WaitReason, WaitReasons},
    open_target::OpenTarget,
    pull_request::{
        CheckRollup, Comment, CommentId, ConflictState, FailedCheck, FailedChecks, MergeInputs,
        MergeState, PullRequestSnapshot, ReviewId, ReviewOpinion,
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
use std::collections::BTreeMap;

fn host() -> Host {
    Host::new("github.com").unwrap()
}
fn repo(name: &str) -> RepositoryName {
    RepositoryName::new("org".into(), name.into()).unwrap()
}
fn actor(name: &str) -> Actor {
    Actor::new(Login::new(name).unwrap(), ActorKind::Human, String::new())
}
fn target(path: &str) -> OpenTarget {
    OpenTarget::new(&format!("https://github.com/{path}"), &host()).unwrap()
}
fn pr(repo_name: &str, number: u32, title: &str, updated: i64) -> PullRequestSnapshot {
    PullRequestSnapshot::new(
        PullRequestRef::new(host(), repo(repo_name), number).unwrap(),
        title.into(),
        target(&format!("org/{repo_name}/pull/{number}")),
        actor(if repo_name == "mine" { "me" } else { "lee" }),
        false,
        Timestamp::new(updated),
        MergeInputs::new(
            ConflictState::Mergeable,
            MergeState::Clean,
            None,
            CheckRollup::None,
        ),
    )
}
fn comment(name: &str, time: i64, excerpt: &str) -> Comment {
    let id = format!("comment-{time}");
    Comment::new(
        CommentId::new(id.clone()),
        actor(name),
        Timestamp::new(time),
        excerpt.into(),
        target(&id),
    )
}
fn review(name: &str, time: i64, verdict: ReviewVerdict) -> ReviewOpinion {
    ReviewOpinion::new(
        ReviewId::new(name.into()),
        actor(name),
        verdict,
        Timestamp::new(time),
        target(name),
    )
}
const READY: MergeReadiness = MergeReadiness::Ready {
    non_required_check_failed: false,
};

fn item(pr: &PullRequestSnapshot, category: AttentionCategory, counted: bool) -> DisplayItem<'_> {
    DisplayItem {
        pull_request: pr,
        attention: Attention::new(category, Counted::from(counted), Muted::No).unwrap(),
        readiness: &READY,
        has_new_activity: false,
    }
}
fn tree(items: &[DisplayItem<'_>], view: View, query: &str) -> DisplayTree {
    let patterns = ["P-{id} {n}/{total}", "P-{id}"]
        .map(|s| PatternRule::new(PatternKind::FillInTemplate, s.into(), true));
    let collapse = CollapseState::new(vec![
        CollapseKey::Section(Repository(repo("api"))),
        CollapseKey::Group(
            Repository(repo("api")),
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
        viewer: &Viewer::new(Account::new(host(), Login::new("me").unwrap())),
        bots: &KnownBots::new(vec![(Login::new("ci[bot]").unwrap(), true)]).unwrap(),
        patterns: &patterns,
        muted: &MutedRepositories::new(vec![(host(), repo("silent"))]).unwrap(),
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
    &rows(&tree.sections()[0].entries()[0])[0]
}
fn order(tree: &DisplayTree) -> Vec<Vec<u32>> {
    tree.sections()[0]
        .entries()
        .iter()
        .map(|e| rows(e).iter().map(|r| r.pull_request().number()).collect())
        .collect()
}

#[test]
fn preview_rows_reuse_the_panel_row_rules() {
    let first = pr("silent", 12, "Fix P-7 2/2", 10);
    let second = pr("silent", 11, "P-7 1/2 Add tests", 11);
    let mine = pr("mine", 3, "P-7 0/2 Draft", 12);
    let missing = pr("silent", 4, "P-7 1/2 Gone", 9);
    let account = Account::new(host(), Login::new("me").unwrap());
    let mut tracked = TrackedPullRequests::new(account.clone());
    let muted = MutedRepositories::new(vec![(host(), repo("silent"))]).unwrap();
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
    assert_eq!(preview.shared_repository, Some(repo("silent")));
    assert_eq!(preview.rows.len(), 2);

    group.members.push(member(&mine, None, 0..7));
    let mixed = preview_rows(&group, &tracked, &muted);
    assert_eq!(mixed.shared_repository, None);
    assert_eq!(mixed.rows.len(), 3);
    assert_eq!(mixed.rows[..2], preview.rows);
    for (row, (request, reference, matched, sequence, new_activity, muted, authored)) in
        mixed.rows.iter().zip([
            (&first, "org/silent #12", 4..11, Some(2), false, true, false),
            (&second, "org/silent #11", 0..7, Some(1), true, true, false),
            (&mine, "org/mine #3", 0..7, None, false, false, true),
        ])
    {
        assert_eq!(row.pull_request(), request.reference());
        assert_eq!(row.reference().text(), reference);
        assert!(row.reference().ranges().is_empty());
        assert_eq!(row.title().text(), request.title());
        assert_eq!(row.title().ranges(), [matched]);
        assert_eq!(row.emphasis(), Normal);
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
    let a = pr("acme", 1, "show", 20);
    let b = pr("Zed", 2, "show", 20);
    let c = pr("c", 3, "show", 30);
    let d = pr("d", 4, "show", 1);
    let extra = pr("d", 5, "hide", 2);
    let quiet = pr("silent", 6, "show", 99);
    let team = pr("acme", 7, "show", 15);
    let items = [
        item(&team, TeamRequest, false),
        item(&d, Respond, true),
        item(&b, Review, true),
        item(&extra, Review, true),
        item(&quiet, Approved, false),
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
                (Repository(repo("d")), 2),
                (Repository(repo("c")), 1),
                (Repository(repo("acme")), 1),
                (Repository(repo("Zed")), 1),
                (Repository(repo("silent")), 0),
            ],
        ),
        (
            ByRepository,
            "show",
            Some(6),
            vec![
                (Repository(repo("c")), 1),
                (Repository(repo("acme")), 2),
                (Repository(repo("Zed")), 1),
                (Repository(repo("d")), 1),
                (Repository(repo("silent")), 1),
            ],
        ),
    ] {
        let result = tree(&items, view, query);
        assert_eq!(result.match_count(), count);
        assert_eq!(
            result
                .sections()
                .iter()
                .map(|s| (s.key().clone(), s.count()))
                .collect::<Vec<_>>(),
            expected
        );
        for section in result.sections() {
            assert_eq!(
                section.muted(),
                section.key() == &Repository(repo("silent"))
            );
            for row in section.entries().iter().flat_map(rows) {
                assert_eq!(
                    row.muted(),
                    view == ForYou && row.pull_request().number() == 6
                );
                assert_eq!(
                    row.emphasis(),
                    match row.pull_request().number() {
                        6 => Quiet,
                        7 => Dimmed,
                        _ => Normal,
                    }
                );
            }
        }
    }
}

#[test]
fn unanswered_lines_keep_the_review_target_even_when_a_comment_is_newer() {
    let request = pr("mine", 1, "Fix", 100)
        .with_reviews(
            vec![],
            vec![
                review("zoe", 2, ReviewVerdict::ChangesRequested),
                review("pat", 9, ReviewVerdict::Approved),
            ],
        )
        .with_comments(
            vec![
                comment("zoe", 8, "later"),
                comment("ben", 5, ""),
                comment("ann", 5, "latest"),
                comment("ann", 1, "old"),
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
                excerpt: Some("latest".into()),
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
    for query in ["pat", "me", "latest"] {
        assert_eq!(tree(&items, ForYou, query).match_count(), Some(0));
    }
}

#[test]
fn change_requests_set_activity_with_or_without_an_earlier_comment() {
    let other = pr("mine", 2, "Other", 100).with_comments(vec![comment("ann", 5, "reply")], vec![]);
    for comments in [vec![comment("zoe", 2, "early")], vec![]] {
        let request = pr("mine", 1, "Fix", 20)
            .with_comments(comments, vec![])
            .with_reviews(
                vec![],
                vec![review("zoe", 8, ReviewVerdict::ChangesRequested)],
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
    let bot = Actor::new(
        Login::new("ci[bot]").unwrap(),
        ActorKind::Bot,
        String::new(),
    );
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
        let opinion = ReviewOpinion::new(
            ReviewId::new("ci".into()),
            bot.clone(),
            verdict,
            Timestamp::new(8),
            target("ci"),
        );
        let request = pr("mine", 1, "Fix", 10).with_reviews(vec![], vec![opinion]);
        let result = tree(&[item(&request, category, true)], ForYou, "");
        let [line] = first(&result).actor_lines() else {
            panic!()
        };
        assert_eq!(line.actors()[0].0, bot);
        assert_eq!(line.activity(), &activity);
    }
}

#[test]
fn waiting_approval_is_quiet_without_a_muted_mark() {
    let request = pr("mine", 1, "Fix", 10)
        .with_reviews(vec![], vec![review("ann", 8, ReviewVerdict::Approved)]);
    let waiting =
        MergeReadiness::Waiting(WaitReasons::new(vec![WaitReason::ChecksRunning]).unwrap());
    let items = [DisplayItem {
        readiness: &waiting,
        ..item(&request, Approved, false)
    }];
    for view in [ForYou, ByRepository] {
        let result = tree(&items, view, "");
        let row = first(&result);
        assert_eq!(row.emphasis(), Quiet);
        assert!(!row.muted() && !result.sections()[0].muted());
        let status = row.status_line().unwrap();
        assert_eq!(status.readiness(), &waiting);
        assert_eq!(status.target(), request.target());
        if view == ByRepository {
            assert_eq!(result.sections()[0].count(), 0);
        }
    }
}

#[test]
fn request_lines_and_reference_highlights() {
    let request = pr("api", 1412, "Fix", 12);
    for (category, who) in [(Review, Me), (TeamRequest, Team)] {
        for (view, text, ranges) in [
            (ForYou, "org/api #1412", &[4..7, 8..11][..]),
            (ByRepository, "#1412", std::slice::from_ref(&(0..3))),
        ] {
            let result = tree(
                &[item(&request, category, category == Review)],
                view,
                "API #14 LeE",
            );
            let row = first(&result);
            assert!(!row.viewer_authored() && !row.new_activity());
            assert!(row.status_line().is_none() && row.sequence().is_none());
            assert_eq!(row.reference().text(), text);
            assert_eq!(row.reference().ranges(), ranges);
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
    let request = pr("mine", 1, "Fix", 50).with_reviews(
        vec![],
        ["ann", "zoe", "ben"]
            .map(|name| {
                review(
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
    let blocked = |items| MergeReadiness::Blocked(Blockers::new(items).unwrap());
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
fn groups_are_local_to_sections_and_search_preserves_membership() {
    let a = pr("a", 1, "P-1 1/2  Café", 10);
    let b = pr("b", 2, "P-1 2/2 Other", 30);
    let c = pr("b", 3, "Café", 20);
    let d = pr("b", 4, "P-1 1/2 Team", 40);
    let items = [
        item(&a, Review, true),
        item(&b, Review, true),
        item(&c, Review, true),
        item(&d, TeamRequest, false),
    ];
    let all = tree(&items, ForYou, "  ");
    assert_eq!(order(&all), [vec![2, 1], vec![3]]);
    assert!(all.sections()[0].collapsed());
    assert!(!all.sections()[1].collapsed());
    let Entry::Group(group) = &all.sections()[0].entries()[0] else {
        panic!()
    };
    assert!(group.collapsed());
    assert_eq!(group.key().name(), "P-1");
    let Entry::Row(single) = &all.sections()[1].entries()[0] else {
        panic!()
    };
    assert_eq!(single.title().text(), "P-1 1/2 Team");
    assert_eq!(single.sequence().unwrap().position(), 1);
    let repos = tree(&items, ByRepository, "");
    assert_eq!(order(&repos), [vec![2, 4], vec![3]]);
    assert!(matches!(&repos.sections()[0].entries()[0], Entry::Group(group) if !group.collapsed()));
    assert!(matches!(repos.sections()[1].entries(), [Entry::Row(_)]));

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
            assert!(result.sections().is_empty());
            continue;
        }
        let [section] = result.sections() else {
            panic!()
        };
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
    let a = pr("api", 1, "P-1 Fix", 10);
    let b = pr("api", 2, "P-1 Other", 20);
    let items = [item(&a, Review, true), item(&b, Review, true)];
    for query in ["", "Other"] {
        let result = tree(&items, ForYou, query);
        let [Entry::Group(group)] = result.sections()[0].entries() else {
            panic!()
        };
        assert_eq!(group.shared_repository(), Some(&repo("api")));
    }
    for (query, collapsed, matches) in [("", true, None), ("P-1", false, Some(2)), ("", true, None)]
    {
        let result = tree(&items, ByRepository, query);
        let [section] = result.sections() else {
            panic!()
        };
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
fn sequence_activity_and_team_blocks_use_only_shown_rows() {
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
    .map(|(n, title, time, category)| (pr("api", n, title, time), category));
    let items: Vec<_> = requests
        .iter()
        .rev()
        .map(|(p, c)| item(p, *c, *c == Review))
        .collect();
    for (query, expected) in [
        (
            "",
            vec![
                vec![6, 7],
                vec![3, 11, 2, 1, 4, 5],
                vec![9],
                vec![10],
                vec![8],
                vec![12, 13],
            ],
        ),
        (
            "keep",
            vec![
                vec![3, 11, 2, 1, 4, 5],
                vec![9],
                vec![10],
                vec![6],
                vec![8],
                vec![12, 13],
            ],
        ),
    ] {
        assert_eq!(order(&tree(&items, ByRepository, query)), expected);
    }
}

#[test]
fn group_titles_keep_original_byte_boundaries_and_join_adjacent_marks() {
    let other = pr("api", 2, "P-1 other", 1);
    for (title, query, text, highlight) in [
        ("  éP-1猫  ", "é 猫", "é猫", 0..5),
        ("  éP-1猫  ", "ép-1猫", "é猫", 0..5),
        ("ab P-1   café  ", "fé", "ab café", 5..8),
        ("abP-1  café", "café", "ab  café", 4..9),
        ("P-1 1/2", "1/2", "P-1 1/2", 4..7),
        ("  猫 P-1  ", "猫", "猫", 0..3),
        ("P-1 1/2 banana", "ana", "banana", 1..6),
    ] {
        let request = pr("api", 1, title, 20);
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
                .map(|t| review("sam", t, ReviewVerdict::Approved))
                .into_iter()
                .collect();
            pr("mine", number, "Fix", updated).with_reviews(vec![], opinions)
        });
    let items = requests
        .each_ref()
        .map(|request| item(request, Approved, true));
    for view in [ForYou, ByRepository] {
        let result = tree(&items, view, "");
        assert_eq!(order(&result), [vec![2], vec![3], vec![1]]);
        let fallback = &rows(&result.sections()[0].entries()[1])[0];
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
        .prop_map(|(snapshot, readiness, bots, muted, enabled, view)| {
            let patterns = enabled
                .then(|| PatternRule::new(PatternKind::FillInTemplate, "P-{id}".into(), true));
            DisplayCase {
                snapshot,
                readiness,
                bots,
                muted,
                patterns: patterns.into_iter().collect(),
                view,
            }
        })
}

impl DisplayCase {
    fn build(&self, query: &str) -> (Vec<&PullRequestRef>, DisplayTree) {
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
            muted: &self.muted,
            collapse: &CollapseState::default(),
            view: self.view,
            query: &SearchQuery::parse(query),
        });
        (items.keys().copied().collect(), tree)
    }
}

fn row_references(tree: &DisplayTree) -> Vec<&PullRequestRef> {
    tree.sections()
        .iter()
        .flat_map(|section| section.entries())
        .flat_map(rows)
        .map(Row::pull_request)
        .collect()
}

proptest! {
    #![proptest_config(strategies::config())]

    #[test]
    fn without_a_query_every_pull_request_appears_once(case in display_case()) {
        let (input, tree) = case.build("");
        let mut shown = row_references(&tree);
        shown.sort();
        prop_assert_eq!(shown, input);
        prop_assert_eq!(tree.match_count(), None);
    }

    #[test]
    fn the_match_count_is_the_number_of_rows(
        case in display_case(),
        query in prop_oneof![strategies::word(), strategies::word().prop_filter("short word", |s| s.chars().count() == 1)],
    ) {
        let (input, tree) = case.build(&query);
        let shown = row_references(&tree);
        prop_assert_eq!(tree.match_count(), Some(shown.len() as u32));
        prop_assert!(shown.iter().all(|reference| input.contains(reference)));
    }
}
