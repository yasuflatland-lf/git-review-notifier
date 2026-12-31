use super::super::{graph_errors::node_results, response::GraphError};
use super::*;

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

#[derive(Clone, Copy, Debug, PartialEq)]
enum SummaryCase {
    Present,
    Title,
    Reviewer,
    Forbidden,
    Deleted,
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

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
}

proptest! {
    #![proptest_config(crate::proptest_config::config(256))]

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
