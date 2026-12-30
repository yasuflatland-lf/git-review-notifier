use super::is_routable;
use crate::{
    fixtures::{fetched, setup, token},
    restore::restore,
    state::AppState,
};
use grn_application::{locale, sync_schedule::NextRun};
use grn_domain::time::Timestamp;
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn timer_uses_the_restored_account_and_the_clock_port() {
    let (d, first, _pending) = setup();
    first.login_with_token(token()).await.unwrap();
    let (session, _) = restore(
        &d.ports(),
        grn_domain::language::ShippedLocales::new(vec!["en".into()]).unwrap(),
    )
    .await;
    let locale = locale::current_locale(&d.ports(), &session).await;
    let (state, runs) = AppState::new(d.ports(), session, &locale);
    d.pull_request_source.fetch.push(Ok(fetched(0, vec![])));
    d.pull_request_source
        .fetch
        .push(Ok(fetched(60_000, vec![])));
    let timer = tokio::spawn(crate::sync_loop::run(state.clone(), runs, || true));
    // Observe between ticks so assertions never race the timer at a second boundary.
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(d.pull_request_source.calls.get().len(), 1);
    for second in 1..=60 {
        d.clock.set(Timestamp::new(second * 1000));
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(
            d.pull_request_source.calls.get().len(),
            if second < 60 { 1 } else { 2 }
        );
    }
    assert_eq!(state.next_run(), NextRun::At(Timestamp::new(120_000)));
    timer.abort();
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
