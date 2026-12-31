use super::*;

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
