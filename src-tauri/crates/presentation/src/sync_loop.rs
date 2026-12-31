use crate::state::AppState;
use std::{sync::Arc, time::Duration};
use tokio::{sync::mpsc, time};

pub async fn run(state: Arc<AppState>, mut runs: mpsc::UnboundedReceiver<u64>) {
    let mut timer = time::interval(Duration::from_secs(1));
    timer.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    let mut previous = None;
    loop {
        tokio::select! {
            _ = timer.tick() => {
                previous = Some(state.tick(previous).await);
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
