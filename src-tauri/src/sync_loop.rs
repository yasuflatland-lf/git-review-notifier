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
            if self.now.millis().saturating_sub(last.now.millis()) > WAKE_GAP_MS {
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

#[test]
fn tick_decisions() {
    use Trigger::*;
    let tick = |ms, online| Tick {
        now: Timestamp::new(ms),
        online,
    };
    let due = NextRun::At(Timestamp::new(1000));
    let idle = NextRun::WhenLoggedIn;
    for (previous, current, next, expected) in [
        (None, tick(1000, true), due, Some(Timer)),
        (None, tick(999, true), due, None),
        (
            Some(tick(0, false)),
            tick(1000, true),
            due,
            Some(NetworkBack),
        ),
        (Some(tick(0, true)), tick(1000, false), idle, None),
        (Some(tick(0, true)), tick(10000, true), idle, None),
        (Some(tick(0, true)), tick(10001, true), idle, Some(Wake)),
        (Some(tick(1000, false)), tick(0, false), due, None),
    ] {
        assert_eq!(current.trigger(previous, next), expected);
    }
}
