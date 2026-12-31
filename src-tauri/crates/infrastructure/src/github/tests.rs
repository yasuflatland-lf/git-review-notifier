mod departed;
mod detail;
mod graph_errors;
mod listed;
mod listing;

use super::*;
use super::{detail::DETAIL, listing::LIST};
use grn_application::testing::FixedClock;
use grn_domain::{
    identity::{ActorKind, Host, Login, PullRequestRef},
    pull_request::{
        CheckRollup, ConflictState, DiscussionCounts, MergeState, PullRequestSnapshot,
        ReviewDecision,
        ReviewRequestTarget::{Me, Team},
        ReviewVerdict,
    },
    time::Timestamp,
};
use proptest::{collection::vec, option, prelude::*, sample::select};
use serde_json::{Value, json};
use std::{cell::RefCell, net::TcpListener};
use time::{Date, OffsetDateTime, Time, UtcOffset};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

const TOKEN: &str = "secret-test-token";

pub(super) fn fixture(name: &str) -> Value {
    let path = format!("{}/fixtures/github/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

pub(super) fn account(login: &str) -> Account {
    Account::new(Host::new("github.com").unwrap(), Login::new(login).unwrap())
}

pub(super) fn now() -> Timestamp {
    Timestamp::new(1_800_000_000_000)
}

pub(super) fn source(uri: &str) -> GitHubSource {
    source_at(uri, now())
}

fn source_at(uri: &str, time: Timestamp) -> GitHubSource {
    let clock = Arc::new(FixedClock::default());
    clock.set(time);
    let mut source = GitHubSource::new(Client::builder().no_proxy().build().unwrap(), clock);
    source.endpoint = Some(uri.parse().unwrap());
    source
}

pub(super) fn ok(value: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(value)
}

pub(super) async fn server(responses: impl IntoIterator<Item = ResponseTemplate>) -> MockServer {
    let server = MockServer::start().await;
    for response in responses {
        Mock::given(method("POST"))
            .respond_with(response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    server
}

pub(super) async fn fetch(
    server: &MockServer,
    old: Option<&Snapshot>,
) -> Result<Fetched, SourceError> {
    source(&server.uri())
        .fetch(&account("me"), &SecretToken::new(TOKEN.into()), old)
        .await
}

pub(super) fn one() -> Value {
    let mut list = fixture("list");
    list["data"]["requested"]["nodes"] = json!([]);
    list
}

pub(super) fn summary() -> Value {
    let mut data = fixture("summaries");
    data["data"]["nodes"].as_array_mut().unwrap().truncate(1);
    data
}

pub(super) fn first(snapshot: &Snapshot) -> &PullRequestSnapshot {
    snapshot.pull_requests().values().next().unwrap()
}

pub(super) async fn initial() -> Snapshot {
    let server = server([ok(one()), ok(summary()), ok(fixture("comments"))]).await;
    fetch(&server, None).await.unwrap().snapshot
}

#[tokio::test]
async fn snapshot_fetch_time_comes_from_the_clock() {
    let server = server([ok(empty_search())]).await;
    let fetched = fetch(&server, None).await.unwrap();
    assert_eq!(fetched.snapshot.fetched_at(), now());
}

#[tokio::test]
async fn a_clock_before_1970_gives_a_fetch_time_of_zero() {
    let server = server([ok(empty_search())]).await;
    let fetched = source_at(&server.uri(), Timestamp::new(-1))
        .fetch(&account("me"), &SecretToken::new(TOKEN.into()), None)
        .await
        .unwrap();
    assert_eq!(fetched.snapshot.fetched_at(), Timestamp::new(0));
}

#[tokio::test]
async fn merges_searches_and_follows_failed_checks() {
    let mut list = fixture("list");
    let duplicate = list["data"]["authored"]["nodes"][0].clone();
    list["data"]["requested"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    let server = server(
        [
            list,
            fixture("summaries"),
            fixture("comments"),
            fixture("checks"),
            fixture("more"),
        ]
        .map(ok),
    )
    .await;
    let result = fetch(&server, None).await.unwrap();
    assert!(!result.truncated);
    assert_eq!(result.snapshot.viewer().account(), &account("me"));
    let prs = result.snapshot.pull_requests();
    assert_eq!(prs.len(), 2);
    let mine = first(&result.snapshot);
    assert_eq!(mine.discussion_counts(), Some(DiscussionCounts::new(2, 1)));
    assert_eq!(mine.opinions()[0].verdict(), ReviewVerdict::Approved);
    assert_eq!(mine.unresolved_threads().len(), 1);
    assert_eq!(
        mine.unresolved_threads()[0].last_comment().id().value(),
        "C3"
    );
    assert_eq!(mine.top_level_comments().len(), 1);
    let comment = &mine.top_level_comments()[0];
    assert_eq!(comment.author().kind(), ActorKind::Bot);
    assert_eq!(comment.excerpt().as_str(), "Please look here.");
    assert_eq!(mine.seen_comments().len(), 3);
    assert_eq!(mine.seen_reviews().len(), 1);
    assert_eq!(mine.merge_inputs().check_rollup(), &CheckRollup::Passing);

    let other = prs.values().last().unwrap();
    assert_eq!(other.author().kind(), ActorKind::Bot);
    assert_eq!(other.latest_viewer_push(), None);
    assert_eq!(other.review_requests(), [Me, Team, Team, Team]);
    let inputs = other.merge_inputs();
    assert_eq!(inputs.conflict_state(), ConflictState::Conflicting);
    assert_eq!(inputs.merge_state(), MergeState::Blocked);
    assert_eq!(
        inputs.review_decision(),
        Some(ReviewDecision::ReviewRequired)
    );
    let CheckRollup::Failing(checks) = inputs.check_rollup() else {
        panic!()
    };
    assert_eq!(checks.items().len(), 2);
    assert_eq!(checks.items()[0].name(), "build");
    assert_eq!(
        checks.items()[0].target().as_str(),
        "https://github.com/org/repo/pull/2/checks"
    );
    assert_eq!(
        checks.items()[1].target().as_str(),
        "https://github.com/org/repo/pull/2#lint"
    );
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 5);
    assert_eq!(requests[0].body_json::<Value>().unwrap()["query"], LIST);
    assert_eq!(
        requests[0].body_json::<Value>().unwrap()["operationName"],
        "Search"
    );
    let batch = requests[1].body_json::<Value>().unwrap();
    assert_eq!(batch["operationName"], "Summaries");
    assert_eq!(batch["variables"], json!({"ids":["PR1","PR2"]}));
    let detail = requests[2].body_json::<Value>().unwrap();
    assert_eq!(detail["operationName"], "Detail");
    let query = detail["query"].as_str().unwrap();
    let (_, threads) = query.split_once("reviewThreads(").unwrap();
    let thread_comments = threads.split("comments(").nth(1).unwrap();
    assert!(thread_comments.contains("publishedAt"));
    assert!(DETAIL.contains("summaryReviews: reviews(last: 100, states: [COMMENTED])"));
    assert_eq!(
        requests[4].body_json::<Value>().unwrap()["variables"],
        json!({"id":"PR2","cursor":"next"})
    );
    for request in requests {
        assert_eq!(request.headers["user-agent"], "git-review-notifier");
        assert_eq!(request.headers["authorization"], format!("Bearer {TOKEN}"));
        assert!(!request.url.as_str().contains(TOKEN));
        assert!(!String::from_utf8_lossy(&request.body).contains(TOKEN));
        for (key, value) in &request.headers {
            if key != "authorization" {
                assert!(!value.to_str().unwrap().contains(TOKEN))
            }
        }
    }
}

#[tokio::test]
async fn reuses_comments_but_refreshes_list_fields_and_detects_truncation() {
    let old = initial().await;
    let mut list = one();
    let mut data = summary();
    let node = &mut data["data"]["nodes"][0];
    node["isDraft"] = json!(true);
    node["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["state"] = json!("EXPECTED");
    list["data"]["requested"]["nodes"] = Value::Array(vec![json!({"id":"PR1"}); 100]);
    let server = server([ok(list), ok(data)]).await;
    let result = fetch(&server, Some(&old)).await.unwrap();
    assert!(result.truncated);
    let pr = first(&result.snapshot);
    assert!(pr.draft());
    assert_eq!(pr.merge_inputs().check_rollup(), &CheckRollup::Pending);
    assert_eq!(pr.top_level_comments(), first(&old).top_level_comments());
    assert_eq!(pr.unresolved_threads(), first(&old).unresolved_threads());
    assert_eq!(
        pr.viewer_latest_review(),
        first(&old).viewer_latest_review()
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn fetches_on_count_time_or_failure_changes_and_retains_seen_ids() {
    let old = initial().await;
    for field in [
        "totalCommentsCount",
        "reviewThreads",
        "updatedAt",
        "commits",
    ] {
        let mut list = summary();
        let node = &mut list["data"]["nodes"][0];
        node["latestOpinionatedReviews"]["nodes"][0]["id"] = json!("R2");
        match field {
            "totalCommentsCount" => node[field] = Value::Null,
            "reviewThreads" => node[field]["nodes"][0]["isResolved"] = json!(true),
            "updatedAt" => node[field] = json!("2026-12-29T12:01:00Z"),
            _ => node[field]["nodes"][0]["commit"]["statusCheckRollup"]["state"] = json!("ERROR"),
        }
        let server = server([ok(one()), ok(list), ok(fixture("more"))]).await;
        let result = fetch(&server, Some(&old)).await.unwrap();
        let pr = first(&result.snapshot);
        assert!(pr.top_level_comments().is_empty());
        assert_eq!(pr.seen_reviews().len(), 2);
        assert_eq!(pr.seen_comments().len(), 3);
        assert_eq!(
            matches!(pr.merge_inputs().check_rollup(), CheckRollup::Failing(_)),
            field == "commits"
        );
    }
}

#[tokio::test]
async fn never_reuses_another_accounts_detail() {
    let old = initial().await;
    let server = server([ok(one()), ok(summary()), ok(fixture("more"))]).await;
    let result = source(&server.uri())
        .fetch(
            &account("other"),
            &SecretToken::new(TOKEN.into()),
            Some(&old),
        )
        .await
        .unwrap();
    assert!(first(&result.snapshot).seen_comments().is_empty());
}

#[tokio::test]
async fn preserves_only_the_affected_entry() {
    let old = initial().await;
    for failure in [
        "enum",
        "malformed",
        "graphql",
        "detail",
        "partial",
        "missing",
    ] {
        let mut list = fixture("summaries");
        let node = &mut list["data"]["nodes"][0];
        node["title"] = json!("Changed");
        let mut replies = Vec::new();
        match failure {
            "enum" => node["mergeStateStatus"] = json!("NEW_STATE"),
            "malformed" => node["isDraft"] = json!(42),
            "graphql" => list["errors"] = json!([{"path":["nodes",0,"title"]}]),
            _ => {
                node["totalCommentsCount"] = json!(9);
                replies.push(match failure {
                    "detail" => ResponseTemplate::new(503),
                    "partial" => {
                        let mut detail = fixture("comments");
                        detail["errors"] = json!([{"path":["node","comments"]}]);
                        ok(detail)
                    }
                    _ => ok(json!({"data":{"node":null}})),
                });
            }
        }
        replies.insert(0, ok(list));
        replies.insert(0, ok(fixture("list")));
        replies.push(ok(fixture("more")));
        let expected = replies.len();
        let server = server(replies).await;
        let result = fetch(&server, Some(&old)).await.unwrap();
        assert_eq!(server.received_requests().await.unwrap().len(), expected);
        assert_eq!(first(&result.snapshot), first(&old));
        assert_eq!(result.snapshot.pull_requests().len(), 2);
    }
}

#[tokio::test]
async fn authorization_and_limits_stop_list_and_detail() {
    for step in 0..=2 {
        for (reply, error) in [
            (ResponseTemplate::new(401), SourceError::Unauthorized),
            (
                ResponseTemplate::new(403)
                    .set_body_string("API rate limit exceeded")
                    .insert_header("x-ratelimit-reset", "123"),
                SourceError::RateLimited { reset: Timestamp::new(123000) },
            ),
            (
                ResponseTemplate::new(403)
                    .insert_header("x-ratelimit-remaining", "0")
                    .insert_header("x-ratelimit-reset", "123"),
                SourceError::RateLimited {
                    reset: Timestamp::new(123000),
                },
            ),
            (
                ResponseTemplate::new(429)
                    .insert_header("x-ratelimit-remaining", "0")
                    .insert_header("x-ratelimit-reset", "123"),
                SourceError::RateLimited { reset: Timestamp::new(123000) },
            ),
            (
                ok(json!({"data":{}, "errors":[{"type":"RATE_LIMITED"},{"type":"FORBIDDEN","message":"secondary-labs"}]}))
                    .insert_header("x-ratelimit-reset", "456"),
                SourceError::RateLimited { reset: Timestamp::new(456000) },
            ),
            (
                ok(fixture("limit")).insert_header("x-ratelimit-reset", "456"),
                SourceError::RateLimited {
                    reset: Timestamp::new(456000),
                },
            ),
        ] {
            let server = server(
                [ok(one()), ok(summary())]
                    .into_iter()
                    .take(step)
                    .chain([reply]),
            )
            .await;
            assert_eq!(fetch(&server, None).await, Err(error));
        }
    }
}

#[tokio::test]
async fn secondary_limits_use_retry_after_or_one_minute() {
    for (response, delay) in [
        (ResponseTemplate::new(429), 60000),
        (
            ResponseTemplate::new(429).insert_header("x-ratelimit-reset", "10"),
            60000,
        ),
        (
            ResponseTemplate::new(429)
                .insert_header("retry-after", "7")
                .insert_header("x-ratelimit-reset", "10"),
            7000,
        ),
        (
            ResponseTemplate::new(403)
                .set_body_string("Secondary rate limit")
                .insert_header("x-ratelimit-reset", "10"),
            60000,
        ),
        (
            ok(json!({"errors":[{"message":"You have exceeded a secondary rate limit"}]}))
                .insert_header("x-ratelimit-reset", "10"),
            60000,
        ),
        (
            ok(fixture("error")).insert_header("x-ratelimit-remaining", "0"),
            60000,
        ),
        (
            ok(json!({"errors":[{"message":"API rate limit exceeded"}]})),
            60000,
        ),
    ] {
        let server = server([response]).await;
        let Err(SourceError::RateLimited { reset }) = fetch(&server, None).await else {
            panic!()
        };
        assert_eq!(reset, Timestamp::new(now().millis() + delay));
    }
}

#[tokio::test]
async fn invalid_authorization_header_is_unavailable() {
    let result = source("http://localhost")
        .fetch(
            &account("me"),
            &SecretToken::new("invalid\nheader".into()),
            None,
        )
        .await;
    assert_eq!(result, Err(SourceError::Unavailable));
}

#[tokio::test]
async fn connection_refused_is_offline() {
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let result = source(&format!("http://{addr}"))
        .fetch(&account("me"), &SecretToken::new(TOKEN.into()), None)
        .await;
    assert_eq!(result, Err(SourceError::Offline));
}

pub(super) fn capture_logs() {
    static CAPTURE: std::sync::Once = std::sync::Once::new();
    CAPTURE.call_once(|| {
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_max_level(tracing::Level::DEBUG)
            .with_writer(|| Log)
            .finish();
        tracing::subscriber::set_global_default(subscriber).unwrap();
    });
    OUTPUT.take();
}

#[tokio::test]
async fn log_capture_can_start_twice() {
    capture_logs();
    capture_logs();
    let server = server([ResponseTemplate::new(503)]).await;
    assert_eq!(fetch(&server, None).await, Err(SourceError::Unavailable));
    assert!(String::from_utf8(OUTPUT.take()).unwrap().contains("WARN"));
}

#[tokio::test]
async fn logs_cost_and_warning_without_secrets_or_response_text() {
    let mut list = fixture("summaries");
    list["data"]["nodes"][1]["mergeable"] = json!(TOKEN);
    let success = server([ok(fixture("list")), ok(list), ok(fixture("comments"))]).await;
    capture_logs();
    assert_eq!(
        fetch(&success, None)
            .await
            .unwrap()
            .snapshot
            .pull_requests()
            .len(),
        1
    );
    let failures = server([
        ResponseTemplate::new(503).set_body_string("private response"),
        ok(json!({"errors":[{"type":"NOT_FOUND","message":"private response"}]})),
        ok(json!({"data":{"authored":{"nodes":"private response"}}})),
    ])
    .await;
    for _ in 0..3 {
        assert_eq!(fetch(&failures, None).await, Err(SourceError::Unavailable));
    }
    let invalid = server([
        ok(empty_search()),
        ok(lookup([ended("private response", 1)])),
    ])
    .await;
    let result = fetch(&invalid, Some(&previous_requests(1))).await.unwrap();
    assert!(result.departed.is_empty());
    let output = String::from_utf8(OUTPUT.take()).unwrap();
    assert_eq!(output.matches("cost=1").count(), 4);
    assert!(
        output
            .lines()
            .any(|line| line.contains("WARN") && line.contains("Departed"))
    );
    assert!(output.contains("unknown mergeable"));
    assert!(
        output
            .lines()
            .any(|line| line.contains("WARN") && line.contains("Search") && line.contains("503"))
    );
    assert!(output.contains("NOT_FOUND"));
    assert!(output.contains("category=Data"));
    assert!(!output.contains("private response"));
    assert!(!output.contains(TOKEN));
}

thread_local! { static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

struct Log;
impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        OUTPUT.with_borrow_mut(|output| output.extend_from_slice(bytes));
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn failing_checks_are_reused_until_recovery() {
    let mut list = fixture("list");
    list["data"]["authored"]["nodes"] = json!([]);
    let mut data = fixture("summaries");
    data["data"]["nodes"].as_array_mut().unwrap().remove(0);
    let mut recovered = data.clone();
    recovered["data"]["nodes"][0]["commits"]["nodes"][0]["commit"]["statusCheckRollup"] =
        Value::Null;
    let server = server([
        ok(list.clone()),
        ok(data.clone()),
        ok(fixture("more")),
        ok(list.clone()),
        ok(data),
        ok(list),
        ok(recovered),
    ])
    .await;
    let initial = fetch(&server, None).await.unwrap();
    let unchanged = fetch(&server, Some(&initial.snapshot)).await.unwrap();
    assert_eq!(
        initial.snapshot.pull_requests(),
        unchanged.snapshot.pull_requests()
    );
    let current = fetch(&server, Some(&unchanged.snapshot)).await.unwrap();
    assert_eq!(
        first(&current.snapshot).merge_inputs().check_rollup(),
        &CheckRollup::None
    );
    assert_eq!(server.received_requests().await.unwrap().len(), 7);
}

fn timestamps() -> impl Strategy<Value = (String, OffsetDateTime)> {
    (
        (1900..=2099, 1u8..=12, 1u8..=28),
        (0u8..=23, 0u8..=59, 0u8..=59),
        "[0-9]{0,9}",
        option::of((select(vec![-1i8, 1]), 0i8..=14, 0i8..=59)),
    )
        .prop_map(|(date, time, digits, zone)| timestamp_text(date, time, digits, zone))
}

fn timestamp_text(
    (year, month, day): (i32, u8, u8),
    (hour, minute, second): (u8, u8, u8),
    digits: String,
    zone: Option<(i8, i8, i8)>,
) -> (String, OffsetDateTime) {
    let mut text = format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}");
    if !digits.is_empty() {
        text.push('.');
        text.push_str(&digits);
    }
    let offset = if let Some((sign, h, m)) = zone {
        text.push(if sign < 0 { '-' } else { '+' });
        text.push_str(&format!("{h:02}:{m:02}"));
        UtcOffset::from_hms(sign * h, sign * m, 0).unwrap()
    } else {
        text.push('Z');
        UtcOffset::UTC
    };

    let nanos = format!("{digits:0<9}").parse().unwrap();
    let date = Date::from_calendar_date(year, month.try_into().unwrap(), day).unwrap();
    let time = Time::from_hms_nano(hour, minute, second, nanos).unwrap();
    let instant = date.with_time(time).assume_offset(offset);
    (text, instant)
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn timestamps_are_utc_milliseconds_rounded_down(
        (text, instant) in timestamps(),
    ) {
        let expected = instant.unix_timestamp() * 1000 + i64::from(instant.millisecond());
        prop_assert_eq!(convert::timestamp(&text).unwrap().millis(), expected);
    }

    #[test]
    fn timestamps_with_a_missing_zone_or_an_invalid_field_are_rejected(
        (mut text, _) in timestamps(),
        field in select(vec!["zone", "month", "day", "hour", "minute"]),
        month in prop_oneof![Just(0u8), 13u8..=99],
        day in prop_oneof![Just(0u8), 32u8..=99],
        hour in 24u8..=99,
        minute in 60u8..=99,
    ) {
        match field {
            "zone" => text.truncate(text.len() - if text.ends_with('Z') { 1 } else { 6 }),
            "month" => text.replace_range(5..7, &format!("{month:02}")),
            "day" => text.replace_range(8..10, &format!("{day:02}")),
            "hour" => text.replace_range(11..13, &hour.to_string()),
            "minute" => text.replace_range(14..16, &minute.to_string()),
            _ => unreachable!(),
        }
        prop_assert!(convert::timestamp(&text).is_err(), "accepted {}", text);
    }
}

#[tokio::test]
async fn reopened_thread_already_has_a_seen_comment() {
    let old = initial().await;
    let mut data = summary();
    data["data"]["nodes"][0]["reviewThreads"]["nodes"][1]["isResolved"] = json!(false);
    let mut detail = fixture("comments");
    detail["data"]["node"]["reviewThreads"]["nodes"][1]["isResolved"] = json!(false);
    let server = server([ok(one()), ok(data), ok(detail)]).await;
    let result = fetch(&server, Some(&old)).await.unwrap();
    let reopened = first(&result.snapshot).unresolved_threads()[1].last_comment();
    assert_eq!(reopened.id().value(), "C4");
    assert!(first(&old).seen_comments().contains(reopened.id()));
}

pub(super) fn converted(node: Value, detail: Value) -> PullRequestSnapshot {
    let account = account("me");
    let reference = convert::reference(&node, account.host()).unwrap();
    let detail = serde_json::from_value(detail["data"]["node"].clone()).unwrap();
    Listed::new(node, &account)
        .unwrap()
        .snapshot(reference, None, Some(detail))
        .unwrap()
}

pub(super) fn empty_search() -> Value {
    let mut list = one();
    list["data"]["authored"]["nodes"] = json!([]);
    list
}

pub(super) fn previous_requests(count: u32) -> Snapshot {
    let requests = (1..=count)
        .map(|number| {
            let mut node = summary()["data"]["nodes"][0].take();
            node["number"] = json!(number);
            node["url"] = json!(format!("https://github.com/org/repo/pull/{number}"));
            let reference = convert::reference(&node, account("me").host()).unwrap();
            let detail =
                serde_json::from_value(fixture("comments")["data"]["node"].take()).unwrap();
            Listed::new(node, &account("me"))
                .unwrap()
                .snapshot(reference, None, Some(detail))
                .unwrap()
        })
        .collect();
    Snapshot::new(now(), Viewer::new(account("me")), requests).unwrap()
}

pub(super) fn ended(state: &str, day: u32) -> Value {
    json!({"state":state,"closedAt":format!("2026-12-{day:02}T12:00:00Z"),
        "mergedBy":null, "timelineItems":{"nodes":[]}})
}

pub(super) fn lookup(nodes: impl IntoIterator<Item = Value>) -> Value {
    let mut data = json!({});
    for (i, node) in nodes.into_iter().enumerate() {
        data[format!("pr{i}")] = json!({"pullRequest":node});
    }
    json!({"data":data})
}

#[tokio::test]
async fn skips_departure_lookup_when_nothing_left_the_snapshot() {
    let old = initial().await;
    let server = server([ok(one()), ok(summary())]).await;
    let result = fetch(&server, Some(&old)).await.unwrap();
    assert_eq!(first(&result.snapshot).reference(), first(&old).reference());
    assert!(result.departed.is_empty());
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        requests[0].body_json::<Value>().unwrap()["operationName"],
        "Search"
    );
    assert_eq!(
        requests[1].body_json::<Value>().unwrap()["operationName"],
        "Summaries"
    );
}

#[tokio::test]
async fn only_older_entries_fall_off_a_truncated_search() {
    let old = initial().await;
    for (cutoff, expected) in [("13", 0), ("12", 1), ("11", 1)] {
        let mut list = empty_search();
        let ids: Vec<_> = (1..=100)
            .map(|i| json!({"id":format!("other{i}")}))
            .collect();
        list["data"]["authored"]["nodes"] = json!(ids);
        let mut responses = vec![ok(list)];
        for batch in ids.chunks(20) {
            let nodes: Vec<_> = batch.iter().map(|item| {
                let hour = if item["id"] == "other98" { cutoff } else { "14" };
                json!({"state":"MERGED","id":item["id"],"updatedAt":format!("2026-12-29T{hour}:00:00Z")})
            }).collect();
            responses.push(ok(json!({"data":{"nodes":nodes}})));
        }
        let before_lookup = responses.len();
        if expected == 1 {
            responses.push(ok(lookup([ended("MERGED", 30)])));
        }
        let server = server(responses).await;
        let result = fetch(&server, Some(&old)).await.unwrap();
        assert_eq!(
            server.received_requests().await.unwrap().len(),
            before_lookup + expected
        );
        assert_eq!(result.departed.len(), expected);
    }
}
