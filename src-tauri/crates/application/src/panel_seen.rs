use crate::{build_display::publish, ports::Ports, session::Session};
use grn_domain::search::SearchQuery;

pub async fn record_panel_seen(ports: &Ports, session: &mut Session) {
    session.query = SearchQuery::parse("");
    if let Some(tracked) = &mut session.tracked {
        tracked.record_panel_closed(ports.clock.now());
        if let Err(error) = ports.snapshot_store.save(tracked).await {
            eprintln!("Failed to save snapshot: {error}");
        }
    }
    publish(ports, session).await;
}
