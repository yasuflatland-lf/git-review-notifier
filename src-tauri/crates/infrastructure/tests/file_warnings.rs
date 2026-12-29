use grn_application::ports::{SettingsStore, SnapshotStore};
use grn_domain::{
    identity::{Account, Host, Login},
    settings::Settings,
    tracking::TrackedPullRequests,
};
use grn_infrastructure::{settings_store::FileSettingsStore, snapshot_store::FileSnapshotStore};
use std::fs;
use tempfile::tempdir;

#[tokio::test]
async fn missing_files_are_silent_and_invalid_files_warn() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("files");
    let a = Account::new(Host::new("github.com").unwrap(), Login::new("a").unwrap());
    let settings = FileSettingsStore::new(dir.clone());
    let snapshots = FileSnapshotStore::new(dir.clone());
    let log = temp.path().join("warnings");
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(fs::File::create(&log).unwrap())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    assert_eq!(settings.load(&a).await.unwrap(), None);
    assert_eq!(settings.load_current_account().await.unwrap(), None);
    assert_eq!(snapshots.load(&a).await.unwrap(), None);
    assert_eq!(fs::read_to_string(&log).unwrap(), "");
    settings
        .save(&Settings::default_for(a.clone()))
        .await
        .unwrap();
    settings.save_current_account(Some(&a)).await.unwrap();
    snapshots
        .save(&TrackedPullRequests::new(a.clone()))
        .await
        .unwrap();
    let paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(paths.len(), 3);
    for raw in [
        "{",
        r#"{"version":999,"data":"different schema"}"#,
        r#"{"version":1,"host":"github.com","login":"","data":null}"#,
    ] {
        for path in &paths {
            fs::write(path, raw).unwrap();
        }
        assert_eq!(settings.load(&a).await.unwrap(), None);
        assert_eq!(settings.load_current_account().await.unwrap(), None);
        assert_eq!(snapshots.load(&a).await.unwrap(), None);
    }
    let warnings = fs::read_to_string(log).unwrap();
    assert_eq!(warnings.matches("WARN").count(), 9);
    assert_eq!(warnings.matches("unknown format version").count(), 3);
}
