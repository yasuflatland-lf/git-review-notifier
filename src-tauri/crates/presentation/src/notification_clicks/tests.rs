use crate::fixtures::{account, setup_unscripted};
use pr_nudger_domain::{notification::NotificationTarget, open_target::OpenTarget};
use std::time::Duration;
use tokio::{sync::mpsc, task::yield_now};

#[tokio::test(start_paused = true)]
async fn panel_click_does_not_wait_for_an_open_click() {
    let (d, state, _) = setup_unscripted();
    let guard = state.session().lock().await;
    let (tx, rx) = mpsc::channel(2);
    let target = OpenTarget::new("https://github.com/", account().host()).unwrap();
    tx.send(NotificationTarget::Open(target.clone()))
        .await
        .unwrap();
    tx.send(NotificationTarget::Panel).await.unwrap();
    drop(tx);
    let mut shown = false;
    tokio::time::timeout(
        Duration::from_secs(1),
        crate::notification_clicks::handle_clicks(state.clone(), rx, || shown = true),
    )
    .await
    .unwrap();
    assert!(shown);
    assert!(d.browser.calls.get().is_empty());
    drop(guard);
    yield_now().await;
    assert_eq!(d.browser.calls.get(), vec![target]);
}
