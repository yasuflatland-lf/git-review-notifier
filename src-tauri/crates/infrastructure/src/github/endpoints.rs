use pr_nudger_domain::identity::Host;
use url::Url;

/// `https://api.<host>/graphql`
pub fn graphql(host: &Host) -> Url {
    Url::parse(&format!("https://api.{}/graphql", host.as_str())).expect("validated GitHub host")
}

#[test]
fn github_endpoint() {
    assert_eq!(
        graphql(&Host::new("github.com").unwrap()).as_str(),
        "https://api.github.com/graphql"
    );
}
