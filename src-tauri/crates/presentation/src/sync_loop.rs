use crate::state::AppState;
use grn_application::sync_schedule::Tick;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time};

pub async fn run(state: Arc<AppState>, mut runs: mpsc::UnboundedReceiver<u64>) {
    let mut timer = time::interval(Duration::from_secs(1));
    timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    let mut previous = None;
    loop {
        tokio::select! {
            _ = timer.tick() => {
                let tick = Tick {
                    now: state.ports.clock.now(),
                    online: state.ports.network_probe.has_route().await,
                };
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
