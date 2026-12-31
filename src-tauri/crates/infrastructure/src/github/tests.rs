use super::*;
use grn_application::testing::FixedClock;
use grn_domain::{
    departure::DepartureOutcome,
    identity::{ActorKind, Host, Login, RepositoryName},
    pull_request::{
        CheckRollup, CheckRunConclusion, ConflictState, DiscussionCounts, MergeState,
        PullRequestSnapshot, ReviewDecision,
        ReviewRequestTarget::{Me, Team},
        ReviewVerdict, StatusState,
    },
    time::Timestamp,
};
use proptest::{collection::vec, option, prelude::*, sample::select, string::string_regex};
use std::{cell::RefCell, net::TcpListener};
use time::{Date, OffsetDateTime, Time, UtcOffset};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

const TOKEN: &str = "secret-test-token";

fn fixture(name: &str) -> Value {
    let path = format!("{}/fixtures/github/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn account(login: &str) -> Account {
    Account::new(Host::new("github.com").unwrap(), Login::new(login).unwrap())
}

fn now() -> Timestamp {
    Timestamp::new(1_800_000_000_000)
}

fn source(uri: &str) -> GitHubSource {
    source_at(uri, now())
}

fn source_at(uri: &str, time: Timestamp) -> GitHubSource {
    let clock = Arc::new(FixedClock::default());
    clock.set(time);
    let mut source = GitHubSource::new(Client::builder().no_proxy().build().unwrap(), clock);
    source.endpoint = Some(uri.parse().unwrap());
    source
}

fn ok(value: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(value)
}

async fn server(responses: impl IntoIterator<Item = ResponseTemplate>) -> MockServer {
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

async fn fetch(server: &MockServer, old: Option<&Snapshot>) -> Result<Fetched, SourceError> {
    source(&server.uri())
        .fetch(&account("me"), &SecretToken::new(TOKEN.into()), old)
        .await
}

fn one() -> Value {
    let mut list = fixture("list");
    list["data"]["requested"]["nodes"] = json!([]);
    list
}

fn summary() -> Value {
    let mut data = fixture("summaries");
    data["data"]["nodes"].as_array_mut().unwrap().truncate(1);
    data
}

fn first(snapshot: &Snapshot) -> &PullRequestSnapshot {
    snapshot.pull_requests().values().next().unwrap()
}

async fn initial() -> Snapshot {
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
async fn snapshot_viewer_is_the_token_owner() {
    let mut list = one();
    list["data"]["viewer"] = json!({"login": "other"});
    let server = server([ok(list), ok(summary()), ok(fixture("comments"))]).await;
    let fetched = fetch(&server, None).await.unwrap();
    assert_eq!(fetched.snapshot.viewer().account(), &account("other"));
}

#[tokio::test]
async fn reviewed_and_requested_overlap_is_summarized_once() {
    let mut list = fixture("list");
    list["data"]["reviewed"]["nodes"] = json!([{"id":"PR2"}, {"id":"PR3"}]);
    let mut summaries = fixture("summaries");
    let mut third = summaries["data"]["nodes"][0].clone();
    third["id"] = json!("PR3");
    third["number"] = json!(3);
    third["url"] = json!("https://github.com/org/repo/pull/3");
    third["author"]["login"] = json!("kai");
    summaries["data"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(third);
    let server = server(
        [
            list,
            summaries,
            fixture("comments"),
            fixture("more"),
            fixture("comments"),
        ]
        .map(ok),
    )
    .await;
    let result = fetch(&server, None).await.unwrap();
    assert_eq!(result.snapshot.pull_requests().len(), 3);
    let requests = server.received_requests().await.unwrap();
    let query = requests[0].body_json::<Value>().unwrap();
    assert!(
        query["query"]
            .as_str()
            .unwrap()
            .contains("is:pr is:open reviewed-by:@me -author:@me archived:false sort:updated-desc")
    );
    let batch = requests[1].body_json::<Value>().unwrap();
    assert_eq!(batch["variables"]["ids"], json!(["PR1", "PR2", "PR3"]));
}

#[tokio::test]
async fn reviewed_forbidden_node_is_skipped_after_both_other_lists() {
    let mut list = fixture("list");
    list["data"]["reviewed"]["nodes"] = json!([{"id":"PR2"}, null]);
    list["errors"] = json!([{"type":"FORBIDDEN","path":["reviewed","nodes",1]}]);
    let server = server(
        [
            list,
            fixture("summaries"),
            fixture("comments"),
            fixture("more"),
        ]
        .map(ok),
    )
    .await;
    assert_eq!(
        fetch(&server, None)
            .await
            .unwrap()
            .snapshot
            .pull_requests()
            .len(),
        2
    );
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
async fn handles_restricted_nodes_and_hidden_reviewers() {
    let mut list = fixture("list");
    list["data"]["authored"]["nodes"][0] = Value::Null;
    list["errors"] = json!([{"type":"FORBIDDEN","path":["authored","nodes",0]}]);
    let mut summaries = fixture("summaries");
    summaries["data"]["nodes"].as_array_mut().unwrap().remove(0);
    summaries["errors"] = json!([
        {"path":["nodes",0,"reviewRequests","nodes",3,"requestedReviewer"]}]);
    let server = server([ok(list), ok(summaries), ok(fixture("more"))]).await;
    let result = fetch(&server, None).await.unwrap();
    assert_eq!(result.snapshot.pull_requests().len(), 1);
    assert_eq!(
        first(&result.snapshot).review_requests(),
        [Me, Team, Team, Team]
    );
}

#[tokio::test]
async fn rejects_incomplete_searches_and_invalid_responses() {
    let mut null = one();
    null["data"]["authored"]["nodes"][0] = Value::Null;
    let mut partial = one();
    partial["errors"] = json!([{"path":["requested"]}]);
    for response in [
        ok(null),
        ok(partial),
        ok(fixture("error")),
        ok(json!({"data":{}})),
        ResponseTemplate::new(200).set_body_string("{"),
        ResponseTemplate::new(503),
        ResponseTemplate::new(403),
    ] {
        let server = server([response]).await;
        assert_eq!(fetch(&server, None).await, Err(SourceError::Unavailable));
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

fn capture_logs() {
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

#[tokio::test]
async fn a_failing_rollup_without_a_readable_failed_check_drops_a_new_pull_request() {
    let mut list = summary();
    list["data"]["nodes"][0]["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["state"] =
        json!("FAILURE");
    let mut detail = fixture("checks");
    let contexts = "/data/node/commits/nodes/0/commit/statusCheckRollup/contexts";
    detail.pointer_mut(contexts).unwrap()["pageInfo"]["hasNextPage"] = json!(false);

    let baseline = server([ok(one()), ok(list.clone()), ok(detail.clone())]).await;
    let snapshot = fetch(&baseline, None).await.unwrap().snapshot;
    assert_eq!(snapshot.pull_requests().len(), 1);
    let pr = snapshot.pull_requests().values().next().unwrap();
    let CheckRollup::Failing(checks) = pr.merge_inputs().check_rollup() else {
        panic!("expected a failing rollup")
    };
    assert_eq!(checks.items().len(), 1);
    assert_eq!(checks.items()[0].name(), "build");

    for conclusion in ["NEW", "SUCCESS", "SKIPPED", "NEUTRAL"] {
        detail.pointer_mut(contexts).unwrap()["nodes"][0]["conclusion"] = json!(conclusion);
        let server = server([ok(one()), ok(list.clone()), ok(detail.clone())]).await;
        assert!(
            fetch(&server, None)
                .await
                .unwrap()
                .snapshot
                .pull_requests()
                .is_empty()
        );
    }
}

#[tokio::test]
async fn fetches_twenty_one_ids_in_two_batches() {
    let mut search = one();
    let ids: Vec<_> = (1..=21).map(|i| format!("PR{i}")).collect();
    search["data"]["authored"]["nodes"] =
        json!(ids.iter().map(|id| json!({"id":id})).collect::<Vec<_>>());
    let restricted =
        json!({"data":{"nodes":vec![Value::Null;20]}, "errors":[{"type":"FORBIDDEN"}]});
    let deleted =
        json!({"data":{"nodes":[null]}, "errors":[{"type":"NOT_FOUND","path":["nodes",0]}]});
    let server = server([ok(search), ok(restricted), ok(deleted)]).await;
    assert!(
        fetch(&server, None)
            .await
            .unwrap()
            .snapshot
            .pull_requests()
            .is_empty()
    );
    let requests = server.received_requests().await.unwrap();
    for (request, batch) in requests[1..].iter().zip(ids.chunks(20)) {
        assert_eq!(
            request.body_json::<Value>().unwrap()["variables"]["ids"],
            json!(batch)
        );
    }
}

#[test]
fn pathless_forbidden_allows_missing_nodes_or_an_intact_search() {
    for node in [Value::Null, json!({"id":"PR1"})] {
        let mut list = fixture("list");
        list["data"]["authored"]["nodes"][0] = node.clone();
        let errors = serde_json::from_value(json!([{"type":"FORBIDDEN"}])).unwrap();
        let (ids, _) =
            search_ids(serde_json::from_value(list["data"].take()).unwrap(), errors).unwrap();
        assert_eq!(ids.len(), if node.is_null() { 1 } else { 2 });
        assert_eq!(ids.last().unwrap(), "PR2");
    }
}

#[tokio::test]
async fn rejects_incomplete_or_failed_batches() {
    for response in [
        ok(json!({"data":{"nodes":[null]}})),
        ok(json!({"data":{"nodes":[]}})),
        ok(json!({"data":{"nodes":[{}]}})),
        ok(json!({"data":{"nodes":[null]},"errors":[{"type":"NOT_FOUND"}]})),
        ResponseTemplate::new(200).set_body_string("{"),
        ResponseTemplate::new(502),
    ] {
        let server = server([ok(one()), response]).await;
        assert_eq!(fetch(&server, None).await, Err(SourceError::Unavailable));
    }
}

fn error_path_entry() -> impl Strategy<Value = Value> {
    let fields = vec![
        "authored",
        "requested",
        "reviewed",
        "nodes",
        "requestedReviewer",
        "title",
    ];
    prop_oneof![
        select(fields).prop_map(Value::from),
        (0u8..=8).prop_map(Value::from),
    ]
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

struct Mapping {
    known: &'static [&'static str],
    reason: &'static str,
    check: fn(),
    error: fn(&str) -> Option<String>,
}

// Keep the expected values typed even though each mapper returns a different enum.
macro_rules! mapping {
    ($map:expr, $reason:literal, $($name:literal => $value:expr),+ $(,)?) => {
        Mapping {
            known: &[$($name),+],
            reason: $reason,
            check: || {
                for (name, expected) in [$(($name, $value)),+] {
                    assert_eq!(($map)(name).unwrap(), expected, "{name}");
                }
            },
            error: |name| ($map)(name).err().map(|e| e.to_string()),
        }
    };
}

const MAPPINGS: &[Mapping] = &[
    mapping!(convert::conflict_state, "unknown mergeable value",
        "MERGEABLE" => ConflictState::Mergeable,
        "CONFLICTING" => ConflictState::Conflicting,
        "UNKNOWN" => ConflictState::Unknown,
    ),
    mapping!(convert::merge_state, "unknown merge state",
        "CLEAN" => MergeState::Clean,
        "HAS_HOOKS" => MergeState::HasHooks,
        "UNSTABLE" => MergeState::Unstable,
        "BLOCKED" => MergeState::Blocked,
        "BEHIND" => MergeState::Behind,
        "DIRTY" => MergeState::Dirty,
        "DRAFT" => MergeState::Draft,
        "UNKNOWN" => MergeState::Unknown,
    ),
    mapping!(convert::review_decision, "unknown review decision",
        "APPROVED" => ReviewDecision::Approved,
        "CHANGES_REQUESTED" => ReviewDecision::ChangesRequested,
        "REVIEW_REQUIRED" => ReviewDecision::ReviewRequired,
    ),
    mapping!(convert::review_verdict, "unknown review state",
        "APPROVED" => Some(ReviewVerdict::Approved),
        "CHANGES_REQUESTED" => Some(ReviewVerdict::ChangesRequested),
        "DISMISSED" => None,
        "COMMENTED" => None,
        "PENDING" => None,
    ),
    mapping!(convert::status, "unknown status state",
        "ERROR" => StatusState::Error,
        "EXPECTED" => StatusState::Expected,
        "FAILURE" => StatusState::Failure,
        "PENDING" => StatusState::Pending,
        "SUCCESS" => StatusState::Success,
    ),
    mapping!(|name| convert::check_run_conclusion(Some(name)), "unknown check conclusion",
        "ACTION_REQUIRED" => Some(CheckRunConclusion::ActionRequired),
        "CANCELLED" => Some(CheckRunConclusion::Cancelled),
        "FAILURE" => Some(CheckRunConclusion::Failure),
        "NEUTRAL" => Some(CheckRunConclusion::Neutral),
        "SKIPPED" => Some(CheckRunConclusion::Skipped),
        "STALE" => Some(CheckRunConclusion::Stale),
        "STARTUP_FAILURE" => Some(CheckRunConclusion::StartupFailure),
        "SUCCESS" => Some(CheckRunConclusion::Success),
        "TIMED_OUT" => Some(CheckRunConclusion::TimedOut),
    ),
];

#[test]
fn github_values_map_to_domain_values() {
    for mapping in MAPPINGS {
        (mapping.check)();
    }
    assert_eq!(convert::check_run_conclusion(None).unwrap(), None);

    let mut node = summary()["data"]["nodes"][0].take();
    node["reviewDecision"] = Value::Null;
    let pr = converted(node, fixture("comments"));
    assert_eq!(pr.merge_inputs().review_decision(), None);
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn unknown_enum_values_are_rejected_with_their_reason(
        index in 0..MAPPINGS.len(),
        value in string_regex("[A-Z_]{0,20}").unwrap(),
    ) {
        let mapping = &MAPPINGS[index];
        prop_assume!(!mapping.known.contains(&value.as_str()));
        prop_assert_eq!((mapping.error)(&value), Some(mapping.reason.to_owned()));
    }
}

fn search() -> impl Strategy<Value = Vec<u32>> {
    prop_oneof![0usize..=3, Just(99), Just(100)].prop_flat_map(|len| vec(0..120u32, len))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SummaryCase {
    Present,
    Title,
    Reviewer,
    Forbidden,
    Deleted,
}

fn reference(owner: String, name: String, number: u32) -> PullRequestRef {
    let repository = RepositoryName::new(owner, name).unwrap();
    PullRequestRef::new(Host::new("github.com").unwrap(), repository, number).unwrap()
}

#[derive(Clone, Debug)]
enum DepartureActor {
    Missing,
    Null,
    User(String),
    Bot(String),
}

impl DepartureActor {
    fn insert(&self, node: &mut Value, key: &str) {
        node[key] = match self {
            Self::Missing => return,
            Self::Null => Value::Null,
            Self::User(login) => json!({"__typename":"User", "login":login}),
            Self::Bot(login) => json!({"__typename":"Bot", "login":login}),
        };
    }
}

fn departure_actor() -> impl Strategy<Value = DepartureActor> {
    prop_oneof![
        Just(DepartureActor::Missing),
        Just(DepartureActor::Null),
        string_regex("[a-z]{1,6}")
            .unwrap()
            .prop_map(DepartureActor::User),
        string_regex("[a-z]{1,6}")
            .unwrap()
            .prop_map(DepartureActor::Bot),
    ]
}

const REPO_PART: &str = "[a-zA-Z0-9\"\\\\{}()$:, \\n-]{1,12}";

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

    #[test]
    fn search_ids_keep_first_occurrences_and_flag_full_searches(
        searches in [search(), search(), search()],
    ) {
        let mut seen = [false; 120];
        let mut expected = Vec::new();
        for &n in searches.iter().flatten() {
            if !seen[n as usize] {
                expected.push(format!("PR{n}"));
                seen[n as usize] = true;
            }
        }
        let [authored, requested, reviewed] = searches.each_ref().map(|ids| Nodes {
            nodes: ids.iter().map(|n| json!({"id": format!("PR{n}")})).collect(),
        });
        let list = List {
            viewer: response::LoginOnly { login: "me".into() },
            authored, requested, reviewed,
        };
        let (ids, limits) = search_ids(list, vec![]).unwrap();
        prop_assert_eq!(ids, expected);
        for (search, limit) in searches.into_iter().zip(limits) {
            let expected_limit = (search.len() == 100).then(|| {
                search.iter().map(|n| format!("PR{n}")).collect()
            });
            prop_assert_eq!(limit, expected_limit);
        }
    }

    #[test]
    fn summary_node_errors_mark_only_their_node(
        (cases, unexplained) in (0usize..=6).prop_flat_map(|len| {
            use SummaryCase::*;
            let case = select(&[Present, Title, Reviewer, Forbidden, Deleted]);
            let kind = select(&[None, Some("FORBIDDEN"), Some("NOT_FOUND"), Some("OTHER")]);
            let missing = if len == 0 { Just(None).boxed() } else { option::of(0..len).boxed() };
            (vec((case, kind), len), missing)
        }),
    ) {
        use SummaryCase::*;
        let mut nodes = Vec::new();
        let mut errors = Vec::new();
        let mut expected = Vec::new();
        for (i, (case, kind)) in cases.into_iter().enumerate() {
            if unexplained == Some(i) {
                nodes.push(Value::Null);
                continue;
            }
            if matches!(case, Forbidden | Deleted) {
                nodes.push(Value::Null);
            } else {
                let node = json!({"id": i});
                expected.push((node.clone(), case == Title));
                nodes.push(node);
            }
            let mut path = vec![json!("nodes"), json!(i)];
            let kind = match case {
                Present => continue,
                Title => {
                    path.push(json!("title"));
                    kind
                }
                Reviewer => {
                    path.extend([json!("reviewRequests"), json!("nodes"), json!(0), json!("requestedReviewer")]);
                    None
                }
                Forbidden => Some("FORBIDDEN"),
                Deleted => Some("NOT_FOUND"),
            };
            errors.push(GraphError { kind: kind.map(String::from), message: None, path: Some(path) });
        }
        let result = if unexplained.is_some() { Err(SourceError::Unavailable) } else { Ok(expected) };
        prop_assert_eq!(node_results(nodes, errors, None), result);
    }

    #[test]
    fn a_departure_follows_the_state_the_merger_and_the_last_closer(
        state in select(&["OPEN", "MERGED", "CLOSED", "LOCKED"]),
        time in prop_oneof![
            (1u8..=28).prop_map(|day| Some(Ok(day))),
            Just(None),
            Just(Some(Err("bad"))),
        ],
        merger in departure_actor(),
        events in prop_oneof![
            Just(None),
            Just(Some(vec![])),
            departure_actor().prop_map(|actor| Some(vec![actor])),
        ],
    ) {
        let reference = reference("org".into(), "repo".into(), 1);
        let mut node = json!({"state":state});
        if let Some(time) = time {
            node["closedAt"] = json!(match time {
                Ok(day) => format!("1970-01-{day:02}T00:00:00Z"),
                Err(bad) => bad.into(),
            });
        }
        merger.insert(&mut node, "mergedBy");
        if let Some(events) = &events {
            let mut nodes = Vec::new();
            for actor in events {
                let mut event = json!({});
                actor.insert(&mut event, "actor");
                nodes.push(event);
            }
            node["timelineItems"] = json!({"nodes": nodes});
        }

        let actual = convert::departure(&reference, &node);
        if state == "OPEN" {
            prop_assert!(matches!(actual, Ok(None)));
            return Ok(());
        }
        let expected = match (state, events.as_deref()) {
            ("MERGED", _) => Some((DepartureOutcome::Merged, &merger)),
            ("CLOSED", Some([])) => Some((DepartureOutcome::Closed, &DepartureActor::Null)),
            ("CLOSED", Some([closer])) => Some((DepartureOutcome::Closed, closer)),
            _ => None,
        };
        let (Some(Ok(day)), Some((outcome, actor))) = (time, expected) else {
            prop_assert!(actual.is_err());
            return Ok(());
        };
        let by = match actor {
            DepartureActor::Missing => {
                prop_assert!(actual.is_err());
                return Ok(());
            }
            DepartureActor::Null => None,
            DepartureActor::User(name) => Some((name.as_str(), ActorKind::Human)),
            DepartureActor::Bot(name) => Some((name.as_str(), ActorKind::Bot)),
        };
        let (closed_at, departure) = actual.unwrap().unwrap();
        prop_assert_eq!(closed_at, Timestamp::new(i64::from(day - 1) * 86_400_000));
        prop_assert_eq!(departure.outcome(), outcome);
        prop_assert_eq!(departure.by().map(|a| (a.login().as_str(), a.kind())), by);
    }

    #[test]
    fn departure_queries_carry_names_only_in_variables(
        inputs in vec((
            string_regex(REPO_PART).unwrap(),
            string_regex(REPO_PART).unwrap(),
            1..=u32::MAX,
        ), 1..=20),
    ) {
        let refs: Vec<_> = inputs.iter().map(|(owner, name, number)| {
            reference(owner.clone(), name.clone(), *number)
        }).collect();
        let fixed = reference("org".into(), "repo".into(), 1);
        let (query, variables) = departure_query(&refs.iter().collect::<Vec<_>>());
        let (fixed_query, _) = departure_query(&vec![&fixed; inputs.len()]);
        prop_assert_eq!(query, fixed_query);
        prop_assert_eq!(variables.as_object().unwrap().len(), 3 * inputs.len());
        for (i, (owner, name, number)) in inputs.iter().enumerate() {
            prop_assert_eq!(&variables[format!("owner{i}")], owner);
            prop_assert_eq!(&variables[format!("name{i}")], name);
            prop_assert_eq!(&variables[format!("number{i}")], number);
        }
    }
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

    #[test]
    fn node_errors_never_panic_and_never_add_nodes(
        (present, authored_len) in (0usize..=6)
            .prop_flat_map(|len| (vec(any::<bool>(), len), option::of(0..=len))),
        errors in vec((
            select(vec![None, Some("FORBIDDEN"), Some("NOT_FOUND"), Some("OTHER")]),
            option::of(vec(error_path_entry(), 0..=5)),
        ), 0..=4),
    ) {
        let nodes: Vec<_> = present.into_iter().enumerate().map(|(i, exists)| {
            if exists { json!({"id": format!("PR{i}")}) } else { Value::Null }
        }).collect();
        let errors = errors.into_iter().map(|(kind, path)| GraphError {
            kind: kind.map(String::from),
            message: None,
            path,
        }).collect();

        let searches = authored_len.map(|n| {
            let end = n + (nodes.len() - n) / 2;
            [("authored", 0..n), ("requested", n..end), ("reviewed", end..nodes.len())]
        });
        if let Ok(results) = node_results(nodes.clone(), errors, searches.as_ref().map(|s| s.as_slice())) {
            prop_assert!(results.len() <= nodes.len());
            let mut remaining = nodes.iter();
            for (node, _) in results {
                prop_assert!(!node.is_null());
                prop_assert!(remaining.any(|input| input == &node));
            }
        }
    }
}

#[test]
fn summary_errors_that_explain_no_null_node_fail_the_batch() {
    for errors in [
        json!([]),
        json!([{"type":"NOT_FOUND"}]),
        json!([{"type":"FORBIDDEN","path":["nodes",1]}]),
        json!([{"type":"FORBIDDEN"},{"path":["nodes",0]}]),
    ] {
        assert_eq!(
            node_results(
                vec![Value::Null],
                serde_json::from_value(errors).unwrap(),
                None
            ),
            Err(SourceError::Unavailable)
        );
    }
}

#[tokio::test]
async fn all_details_unavailable_fails_first_sync() {
    let server = server([ok(one()), ok(summary()), ResponseTemplate::new(503)]).await;
    assert_eq!(fetch(&server, None).await, Err(SourceError::Unavailable));
}

#[tokio::test]
async fn all_details_unavailable_with_previous_tolerates_only_one_failure() {
    let old = initial().await;
    let mut data = summary();
    data["data"]["nodes"][0]["totalCommentsCount"] = json!(9);
    let single = server([ok(one()), ok(data), ResponseTemplate::new(503)]).await;
    assert_eq!(
        fetch(&single, Some(&old))
            .await
            .unwrap()
            .snapshot
            .pull_requests(),
        old.pull_requests()
    );

    let mut data = fixture("summaries");
    data["data"]["nodes"][0]["totalCommentsCount"] = json!(9);
    let both = server([
        ok(fixture("list")),
        ok(data),
        ResponseTemplate::new(503),
        ResponseTemplate::new(503),
    ])
    .await;
    assert_eq!(
        fetch(&both, Some(&old)).await,
        Err(SourceError::Unavailable)
    );
}

#[tokio::test]
async fn dropped_detail_keeps_only_that_previous_entry() {
    let old = initial().await;
    let mut data = fixture("summaries");
    data["data"]["nodes"][0]["totalCommentsCount"] = json!(9);
    let server = server([ok(fixture("list")), ok(data)]).await;
    Mock::given(wiremock::matchers::body_partial_json(
        json!({"operationName":"Detail","variables":{"id":"PR1"}}),
    ))
    .respond_with_err(|_: &wiremock::Request| {
        std::io::Error::from(std::io::ErrorKind::ConnectionReset)
    })
    .expect(1)
    .mount(&server)
    .await;
    Mock::given(method("POST"))
        .respond_with(ok(fixture("more")))
        .expect(1)
        .mount(&server)
        .await;
    let result = fetch(&server, Some(&old)).await.unwrap();
    assert_eq!(first(&result.snapshot), first(&old));
    assert_eq!(result.snapshot.pull_requests().len(), 2);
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

#[test]
fn latest_viewer_push_counts_the_web_commit_but_skips_later_commits_by_kim_and_a_merge() {
    let pr = converted(summary()["data"]["nodes"][0].take(), fixture("comments"));
    assert_eq!(
        pr.latest_viewer_push(),
        Some(convert::timestamp("2026-12-29T10:00:00Z").unwrap())
    );
}

#[tokio::test]
async fn keeps_the_viewers_push_when_kim_becomes_the_committer() {
    let old = initial().await;
    let mut data = summary();
    let commit = &mut data["data"]["nodes"][0]["recentCommits"]["nodes"][0]["commit"];
    commit["committer"] = json!({"user": {"login": "kim"}});
    commit["committedViaWeb"] = json!(false);
    let server = server([ok(one()), ok(data)]).await;
    let result = fetch(&server, Some(&old)).await.unwrap();
    assert_eq!(
        first(&result.snapshot).latest_viewer_push(),
        Some(convert::timestamp("2026-12-29T10:00:00Z").unwrap())
    );
}

#[test]
fn participation_checks_the_first_comment_and_recent_submitted_replies() {
    for (first, state, recent, expected) in [
        ("me", "SUBMITTED", "kim", true),
        ("me", "PENDING", "kim", false),
        ("kim", "SUBMITTED", "me", true),
        ("kim", "SUBMITTED", "kim", false),
    ] {
        let mut detail = fixture("comments");
        let thread = &mut detail["data"]["node"]["reviewThreads"]["nodes"][0];
        let mut reply = thread["comments"]["nodes"][0].clone();
        reply["replyTo"] = json!({"state": state, "author": {"login": first}});
        // Only the ten replies fit in the query, so the first comment appears only in replyTo.
        let mut replies = vec![reply; 10];
        for (index, reply) in replies.iter_mut().take(9).enumerate() {
            reply["id"] = json!(format!("earlier-{index}"));
        }
        replies[0]["author"]["login"] = json!(recent);
        thread["comments"]["nodes"] = json!(replies);
        let pr = converted(summary()["data"]["nodes"][0].take(), detail);
        let thread = &pr.unresolved_threads()[0];
        assert_eq!(thread.viewer_took_part(), expected);
        assert_eq!(thread.last_comment().id().value(), "C3");
    }
}

#[test]
fn only_submitted_viewer_reviews_have_a_time() {
    let at = "2026-12-29T12:00:00Z";
    for (review, expected) in [
        (
            json!({"state":"COMMENTED","submittedAt":at}),
            Some(convert::timestamp(at).unwrap()),
        ),
        (json!({"state":"PENDING","submittedAt":at}), None),
        (Value::Null, None),
    ] {
        let mut detail = fixture("comments");
        detail["data"]["node"]["viewerLatestReview"] = review;
        let pr = converted(summary()["data"]["nodes"][0].take(), detail);
        assert_eq!(pr.viewer_latest_review(), expected);
    }
}

#[test]
fn thread_comment_uses_publication_time() {
    let mut detail = fixture("comments");
    let thread = &mut detail["data"]["node"]["reviewThreads"]["nodes"][0];
    let comment = &mut thread["comments"]["nodes"][0];
    comment["createdAt"] = json!("2026-12-29T10:00:00Z");
    comment["publishedAt"] = json!("2026-12-29T10:30:00Z");
    let pr = converted(summary()["data"]["nodes"][0].take(), detail);
    assert_eq!(
        pr.unresolved_threads()[0].last_comment().time(),
        convert::timestamp("2026-12-29T10:30:00Z").unwrap()
    );
}

#[test]
fn thread_comment_without_publication_time_keeps_creation_time() {
    let pr = converted(summary()["data"]["nodes"][0].take(), fixture("comments"));
    assert_eq!(
        pr.unresolved_threads()[0].last_comment().time(),
        convert::timestamp("2026-12-29T12:00:00Z").unwrap()
    );
}

#[test]
fn pending_replies_neither_hide_comments_nor_count_as_seen() {
    let mut detail = fixture("comments");
    let threads = &mut detail["data"]["node"]["reviewThreads"]["nodes"];
    let mut draft = threads[0]["comments"]["nodes"][0].clone();
    draft["author"]["login"] = json!("me");
    draft["state"] = json!("PENDING");
    draft["id"] = json!("draft");
    threads[0]["comments"]["nodes"][0]["state"] = json!("SUBMITTED");
    threads[0]["comments"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(draft.clone());
    draft["id"] = json!("only-draft");
    threads[1]["comments"]["nodes"] = json!([draft]);
    threads[1]["isResolved"] = json!(false);
    let pr = converted(summary()["data"]["nodes"][0].take(), detail);
    assert_eq!(pr.unresolved_threads().len(), 1);
    assert_eq!(pr.unresolved_threads()[0].last_comment().id().value(), "C3");
    assert!(!pr.unresolved_threads()[0].viewer_took_part());
    assert_eq!(pr.seen_comments().len(), 2);
    assert!(
        pr.seen_comments()
            .contains(pr.unresolved_threads()[0].last_comment().id())
    );
}

#[tokio::test]
async fn skips_closed_or_merged_summaries_even_with_field_errors() {
    let old = initial().await;
    for state in ["CLOSED", "MERGED"] {
        let mut data = summary();
        data["data"]["nodes"][0]["state"] = json!(state);
        data["errors"] = json!([{"path":["nodes",0,"title"]}]);
        let server = server([ok(one()), ok(data), ok(lookup([ended(state, 1)]))]).await;
        let result = fetch(&server, Some(&old)).await.unwrap();
        assert!(result.snapshot.pull_requests().is_empty());
        assert_eq!(result.departed.len(), 1);
    }
}

#[tokio::test]
async fn hidden_reviewer_is_tolerated_even_on_the_last_point() {
    for (kind, message, remaining) in [
        ("FORBIDDEN", "ratelimit-labs", "1"),
        ("NOT_FOUND", "secondary rate limit", "1"),
        ("FORBIDDEN", "hidden", "0"),
    ] {
        let mut data = summary();
        data["data"]["nodes"][0]["reviewRequests"]["nodes"] = json!([{"requestedReviewer":null}]);
        data["errors"] = json!([{"type":kind,"message":message,"path":["nodes",0,"reviewRequests","nodes",0,"requestedReviewer"]}]);
        let server = server([
            ok(one()),
            ok(data).insert_header("x-ratelimit-remaining", remaining),
            ok(fixture("comments")),
        ])
        .await;
        assert_eq!(
            first(&fetch(&server, None).await.unwrap().snapshot).review_requests(),
            [Team]
        );
    }
}

fn converted(node: Value, detail: Value) -> PullRequestSnapshot {
    let account = account("me");
    let reference = convert::reference(&node, account.host()).unwrap();
    let detail = serde_json::from_value(detail["data"]["node"].clone()).unwrap();
    Listed::new(node, &account)
        .unwrap()
        .snapshot(reference, None, Some(detail))
        .unwrap()
}

#[test]
fn review_summaries_join_top_level_comments_in_time_order() {
    let pr = converted(
        summary()["data"]["nodes"][0].take(),
        fixture("review-summaries"),
    );
    let comments = pr.top_level_comments();
    assert_eq!(
        comments.iter().map(|c| c.id().value()).collect::<Vec<_>>(),
        ["PRR1", "C1", "PRR6"]
    );
    let review = &comments[0];
    assert_eq!(review.author().login().as_str(), "kim");
    assert_eq!(review.excerpt().as_str(), "Please explain.");
    assert_eq!(
        review.time(),
        convert::timestamp("2026-12-29T11:59:00Z").unwrap()
    );
    assert_eq!(
        review.target().as_str(),
        "https://github.com/org/repo/pull/1#pullrequestreview-1"
    );
    assert!(pr.seen_comments().contains(review.id()));
}

#[test]
fn unknown_reviewer_type_is_ignored() {
    let mut node = fixture("summaries")["data"]["nodes"][0].take();
    let baseline = converted(node.clone(), fixture("comments"));
    node["reviewRequests"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"requestedReviewer": {"__typename": "NewKind"}}));
    let pr = converted(node, fixture("comments"));
    assert_eq!(pr.review_requests(), baseline.review_requests());
}

#[test]
fn unknown_check_type_is_skipped() {
    let mut detail = fixture("more");
    let rollup = &mut detail["data"]["node"]["commits"]["nodes"][0]["commit"]["statusCheckRollup"];
    rollup["contexts"]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"__typename": "NewKind"}));
    let pr = converted(fixture("summaries")["data"]["nodes"][1].take(), detail);
    let CheckRollup::Failing(checks) = pr.merge_inputs().check_rollup() else {
        panic!()
    };
    let names: Vec<_> = checks.items().iter().map(|check| check.name()).collect();
    assert_eq!(names, ["lint"]);
}

fn empty_search() -> Value {
    let mut list = one();
    list["data"]["authored"]["nodes"] = json!([]);
    list
}

fn previous_requests(count: u32) -> Snapshot {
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

fn ended(state: &str, day: u32) -> Value {
    json!({"state":state,"closedAt":format!("2026-12-{day:02}T12:00:00Z"),
        "mergedBy":null, "timelineItems":{"nodes":[]}})
}

fn lookup(nodes: impl IntoIterator<Item = Value>) -> Value {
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
async fn a_departure_names_its_actor_and_an_open_pull_request_has_none() {
    let mut person = ended("MERGED", 5);
    person["mergedBy"] = json!({"__typename":"User","login":"kai"});
    let mut bot = ended("CLOSED", 4);
    bot["timelineItems"]["nodes"] = json!([{"actor":{"__typename":"Bot","login":"cleanup"}}]);
    let server = server([
        ok(empty_search()),
        ok(lookup([
            person,
            bot,
            json!({"state":"OPEN","closedAt":null}),
        ])),
    ])
    .await;
    let result = fetch(&server, Some(&previous_requests(3))).await.unwrap();
    let actual: Vec<_> = result
        .departed
        .iter()
        .map(|d| {
            (
                d.reference().number(),
                d.outcome(),
                d.by().map(|a| (a.login().as_str(), a.kind())),
            )
        })
        .collect();
    use DepartureOutcome::{Closed, Merged};
    assert_eq!(
        actual,
        [
            (1, Merged, Some(("kai", ActorKind::Human))),
            (2, Closed, Some(("cleanup", ActorKind::Bot))),
        ]
    );
}

#[tokio::test]
async fn skips_only_inaccessible_or_invalid_departures() {
    let mut data = lookup([
        Value::Null,
        Value::Null,
        ended("UNKNOWN", 1),
        ended("MERGED", 2),
        ended("CLOSED", 3),
        ended("MERGED", 4),
    ]);
    data["data"]["pr0"] = Value::Null;
    data["data"]["pr3"]["pullRequest"]["closedAt"] = json!("bad");
    data["errors"] = json!([{"type":"FORBIDDEN","path":["pr0"]},{"type":"NOT_FOUND","path":["pr1","pullRequest"]},{"path":["pr5","pullRequest","mergedBy"]}]);
    let server = server([ok(empty_search()), ok(data)]).await;
    let result = fetch(&server, Some(&previous_requests(6))).await.unwrap();
    assert_eq!(result.departed.len(), 1);
    assert_eq!(result.departed[0].reference().number(), 5);
    assert!(result.departed[0].by().is_none());
}

#[tokio::test]
async fn keeps_readable_departures_when_access_errors_have_no_path() {
    for kind in ["FORBIDDEN", "NOT_FOUND"] {
        let mut data = lookup([Value::Null, ended("MERGED", 1)]);
        data["data"]["pr0"] = Value::Null;
        data["errors"] = json!([{"type":kind}]);
        let server = server([ok(empty_search()), ok(data)]).await;
        let result = fetch(&server, Some(&previous_requests(2))).await.unwrap();
        assert_eq!(result.departed.len(), 1, "{kind}");
        assert_eq!(result.departed[0].reference().number(), 2, "{kind}");
    }
}

#[tokio::test]
async fn batches_departures_by_reference_and_sorts_across_batches() {
    let server = server([
        ok(empty_search()),
        ok(lookup((1..=20).map(|day| ended("MERGED", day)))),
        ok(lookup([ended("CLOSED", 21)])),
    ])
    .await;
    let result = fetch(&server, Some(&previous_requests(21))).await.unwrap();
    assert_eq!(
        result
            .departed
            .iter()
            .map(|d| d.reference().number())
            .collect::<Vec<_>>(),
        (1..=21).rev().collect::<Vec<_>>()
    );
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 3);
    for (request, numbers) in requests[1..].iter().zip([1..=20, 21..=21]) {
        let body = request.body_json::<Value>().unwrap();
        assert_eq!(body["operationName"], "Departed");
        let query = body["query"].as_str().unwrap();
        assert_eq!(
            query.matches("repository(").count(),
            numbers.clone().count()
        );
        assert!(query.contains("rateLimit"));
        assert!(query.contains("timelineItems(last: 1, itemTypes: CLOSED_EVENT)"));
        for (i, number) in numbers.enumerate() {
            assert!(query.contains(&format!(
                "pr{i}: repository(owner: $owner{i}, name: $name{i})"
            )));
            assert!(query.contains(&format!("pullRequest(number: $number{i})")));
            assert_eq!(body["variables"][format!("owner{i}")], "org");
            assert_eq!(body["variables"][format!("name{i}")], "repo");
            assert_eq!(body["variables"][format!("number{i}")], number);
        }
    }
}

#[tokio::test]
async fn failed_departure_batch_does_not_stop_the_next_batch_or_restore_entries() {
    let old = previous_requests(21);
    for failure in [
        ResponseTemplate::new(503),
        ResponseTemplate::new(429),
        ResponseTemplate::new(200).set_body_string("{"),
        ok(json!({"data":null})),
        ok(json!({"errors":[{"type":"INTERNAL"}],"data":lookup([ended("MERGED",2)])["data"]})),
    ] {
        let server = server([
            ok(empty_search()),
            failure,
            ok(lookup([ended("MERGED", 1)])),
        ])
        .await;
        let result = fetch(&server, Some(&old)).await.unwrap();
        assert!(result.snapshot.pull_requests().is_empty());
        assert_eq!(result.departed.len(), 1);
        assert_eq!(result.departed[0].reference().number(), 21);
    }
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
