use super::super::departed::{departure, departure_query};
use super::*;
use pr_nudger_domain::{departure::DepartureOutcome, identity::RepositoryName};
use proptest::string::string_regex;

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

        let actual = departure(&reference, &node);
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
