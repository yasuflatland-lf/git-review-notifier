use crate::state::AppState;
use grn_application::sync_schedule::Tick;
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
                state.tick(previous, tick);
                if state.update_due(tick) {
                    let state = state.clone();
                    tokio::spawn(async move { state.run_update_check().await });
                }
                if state.take_announce_request() {
                    let state = state.clone();
                    tokio::spawn(async move { state.announce_update().await });
                }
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
mod tests;
