use pr_nudger_application::ports::NetworkProbe;
use std::net::{IpAddr, UdpSocket};

pub struct RouteProbe;

#[async_trait::async_trait]
impl NetworkProbe for RouteProbe {
    async fn has_route(&self) -> bool {
        tokio::task::spawn_blocking(has_route)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "Could not join the network probe task");
                false
            })
    }
}

fn has_route() -> bool {
    [("0.0.0.0:0", "192.0.2.1:9"), ("[::]:0", "[2001:db8::1]:9")]
        .into_iter()
        .any(|(bind, peer)| local_ip(bind, peer).is_ok_and(is_routable))
}

fn local_ip(bind: &str, peer: &str) -> std::io::Result<IpAddr> {
    let socket = UdpSocket::bind(bind)?;
    socket.connect(peer)?;
    Ok(socket.local_addr()?.ip())
}

fn is_routable(ip: IpAddr) -> bool {
    !ip.is_loopback()
        && !ip.is_unspecified()
        && match ip {
            IpAddr::V4(ip) => !ip.is_link_local(),
            IpAddr::V6(ip) => !ip.is_unicast_link_local(),
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routable_addresses() {
        for (address, expected) in [
            ("127.0.0.1", false),
            ("::1", false),
            ("0.0.0.0", false),
            ("::", false),
            ("169.254.1.1", false),
            ("fe80::1", false),
            ("192.168.1.2", true),
            ("2001:db8::1", true),
        ] {
            assert_eq!(is_routable(address.parse().unwrap()), expected, "{address}");
        }
    }

    #[tokio::test]
    async fn route_probe_answers_without_panicking() {
        RouteProbe.has_route().await;
    }
}
