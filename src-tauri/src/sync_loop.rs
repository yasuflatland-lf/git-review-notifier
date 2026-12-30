use crate::state::AppState;
use grn_application::sync_schedule::{NextRun, Trigger};
use grn_domain::time::Timestamp;
use std::{
    net::{IpAddr, UdpSocket},
    sync::Arc,
    time::Duration,
};
use tokio::{sync::mpsc, time};

pub fn has_route() -> bool {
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

const WAKE_GAP_MS: i64 = 10_000;

#[derive(Clone, Copy)]
struct Tick {
    now: Timestamp,
    online: bool,
}

impl Tick {
    fn trigger(self, previous: Option<Self>, next: NextRun) -> Option<Trigger> {
        if let Some(last) = previous {
            if self.now.millis().abs_diff(last.now.millis()) > WAKE_GAP_MS as u64 {
                return Some(Trigger::Wake);
            }
            if self.online && !last.online {
                return Some(Trigger::NetworkBack);
            }
        }
        matches!(next, NextRun::At(due) if self.now >= due).then_some(Trigger::Timer)
    }
}

pub async fn run(
    state: Arc<AppState>,
    mut runs: mpsc::UnboundedReceiver<u64>,
    probe: fn() -> bool,
) {
    let mut timer = time::interval(Duration::from_secs(1));
    timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    let mut previous = None;
    loop {
        tokio::select! {
            _ = timer.tick() => {
                let tick = Tick { now: state.ports.clock.now(), online: probe() };
                state.trigger_if(|next| tick.trigger(previous, next));
                previous = Some(tick);
            }
            run = runs.recv() => {
                let Some(generation) = run else {return};
                let state = state.clone();
                tokio::spawn(async move { state.run_sync(generation).await });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{prelude::*, sample::select};

    fn times() -> impl Strategy<Value = (i64, i64, i64)> {
        (-30_000i64..=30_000).prop_flat_map(|now| {
            let at_offset = move |offset: i64| (now + offset).clamp(-30_000, 30_000);
            let previous = prop_oneof![
                1 => -30_000i64..=30_000,
                3 => select(vec![0, -9999, 9999, -10_000, 10_000, -10_001, 10_001]).prop_map(at_offset),
            ];
            let due = prop_oneof![
                1 => -30_000i64..=30_000,
                3 => select(vec![-1, 0, 1]).prop_map(at_offset),
            ];
            (Just(now), previous, due)
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn a_tick_produces_the_first_matching_trigger(
            (now, last, due) in times(),
            online in any::<bool>(),
            was_online in any::<bool>(),
            has_previous in any::<bool>(),
            scheduled in any::<bool>(),
        ) {
            let current = Tick { now: Timestamp::new(now), online };
            let previous = has_previous.then_some(Tick {
                now: Timestamp::new(last),
                online: was_online,
            });
            let next = if scheduled {
                NextRun::At(Timestamp::new(due))
            } else {
                NextRun::WhenLoggedIn
            };
            let expected = match () {
                _ if has_previous && (now - last).abs() > 10_000 => Some(Trigger::Wake),
                _ if has_previous && !was_online && online => Some(Trigger::NetworkBack),
                _ if scheduled && now >= due => Some(Trigger::Timer),
                _ => None,
            };
            prop_assert_eq!(current.trigger(previous, next), expected);
        }
    }
}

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
