use grn_domain::identity::Host;
use url::Url;

pub fn graphql(host: &Host) -> Url {
    graphql_url(host.as_str())
}

fn graphql_url(host: &str) -> Url {
    match host {
        "github.com" => Url::parse("https://api.github.com/graphql"),
        _ => Url::parse(&format!("https://{host}/api/graphql")),
    }
    .expect("validated GitHub host")
}

#[test]
fn github_endpoint() {
    assert_eq!(
        graphql(&Host::new("github.com").unwrap()).as_str(),
        "https://api.github.com/graphql"
    );
}

#[test]
fn enterprise_endpoint() {
    assert_eq!(
        graphql_url("git.example.com").as_str(),
        "https://git.example.com/api/graphql"
    );
}
