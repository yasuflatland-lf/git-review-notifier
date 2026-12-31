use super::super::{
    listing::search_ids,
    response::{List, Nodes},
};
use super::*;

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

fn search() -> impl Strategy<Value = Vec<u32>> {
    prop_oneof![0usize..=3, Just(99), Just(100)].prop_flat_map(|len| vec(0..120u32, len))
}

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
