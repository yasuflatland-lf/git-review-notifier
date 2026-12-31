use super::super::{rate_limit, response::GraphError};
use super::*;
use reqwest::header::HeaderMap;

#[derive(Clone, Debug)]
enum Signal {
    TooManyRequests,
    Forbidden(&'static str),
    Graphql { has_data: bool, errors: Value },
}

fn signal() -> impl Strategy<Value = Signal> {
    let bodies = select(&[
        "",
        "Forbidden",
        "API rate limit exceeded",
        "You have exceeded a secondary rate limit",
    ]);
    let errors = select(vec![
        json!([]),
        json!([{"type":"RATE_LIMITED"}]),
        json!([{"type":"RATE_LIMIT"}]),
        json!([{"message":"API rate limit exceeded"}]),
        json!([{"message":"secondary rate limit"}]),
        json!([{"type":"FORBIDDEN","message":"secondary rate limit"}]),
        json!([{"message":"Unavailable"}]),
    ]);
    prop_oneof![
        Just(Signal::TooManyRequests),
        bodies.prop_map(Signal::Forbidden),
        (any::<bool>(), errors).prop_map(|(has_data, errors)| Signal::Graphql { has_data, errors }),
    ]
}

proptest! {
    #![proptest_config(crate::proptest_config::config(2048))]

    #[test]
    fn a_limit_waits_for_retry_after_then_the_quota_reset_then_one_minute(
        retry in option::of(0i64..=3600),
        reset in option::of(0i64..=4_000_000_000),
        remaining in select(&[None, Some("0"), Some("1")]),
        signal in signal(),
    ) {
        let now = now();
        let mut headers = HeaderMap::new();
        if let Some(seconds) = retry {
            headers.insert("retry-after", seconds.into());
        }
        if let Some(time) = reset {
            headers.insert("x-ratelimit-reset", time.into());
        }
        if let Some(value) = remaining {
            headers.insert("x-ratelimit-remaining", value.parse().unwrap());
        }

        let exhausted = remaining == Some("0");
        let (actual, limited, secondary) = match signal {
            Signal::TooManyRequests => (Some(rate_limit::too_many_requests(&headers, now)), true, true),
            Signal::Forbidden(body) => (
                rate_limit::forbidden(&headers, body, now),
                exhausted || retry.is_some() || body.contains("rate limit"),
                body.contains("secondary"),
            ),
            Signal::Graphql { has_data, errors } => {
                let kind = errors[0]["type"].as_str();
                let message = match kind {
                    Some("FORBIDDEN" | "NOT_FOUND") => "",
                    _ => errors[0]["message"].as_str().unwrap_or_default(),
                };
                let limited = (exhausted && !has_data && errors != json!([]))
                    || matches!(kind, Some("RATE_LIMITED" | "RATE_LIMIT"))
                    || message.contains("rate limit");
                let secondary = message.contains("secondary");
                let errors: Vec<GraphError> = serde_json::from_value(errors).unwrap();
                (rate_limit::graphql(&headers, has_data, &errors, now), limited, secondary)
            }
        };
        let expected = limited.then(|| match (retry, reset) {
            (Some(seconds), _) => now.millis() + seconds * 1000,
            (None, Some(time)) if exhausted || !secondary => time * 1000,
            _ => now.millis() + 60_000,
        });
        prop_assert_eq!(actual, expected.map(Timestamp::new));
    }
}
