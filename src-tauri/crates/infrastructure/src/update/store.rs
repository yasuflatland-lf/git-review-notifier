use crate::versioned_file::{self, Unreadable};
use async_trait::async_trait;
use grn_application::{errors::StoreError, ports::UpdateStore};
use grn_domain::update::{AppVersion, UpdateState};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const VERSION: u64 = 1;

pub struct FileUpdateStore {
    path: PathBuf,
}

impl FileUpdateStore {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            path: dir.join("update.json"),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct UpdateFile {
    version: u64,
    data: StoredState,
}

#[derive(Serialize, Deserialize)]
struct StoredState {
    latest: Option<String>,
    announced: Option<String>,
}

#[async_trait]
impl UpdateStore for FileUpdateStore {
    async fn save(&self, state: &UpdateState) -> Result<(), StoreError> {
        let file = UpdateFile {
            version: VERSION,
            data: StoredState {
                latest: state.latest().map(ToString::to_string),
                announced: state.announced().map(ToString::to_string),
            },
        };
        versioned_file::save(self.path.clone(), file).await
    }

    async fn load(&self) -> Result<Option<UpdateState>, StoreError> {
        versioned_file::load(
            VERSION,
            self.path.clone(),
            Unreadable::Ignore,
            |file: UpdateFile| {
                let StoredState { latest, announced } = file.data;
                Ok(UpdateState::new(
                    latest.as_deref().map(AppVersion::parse).transpose()?,
                    announced.as_deref().map(AppVersion::parse).transpose()?,
                ))
            },
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::fs;
    use tempfile::tempdir;

    #[tokio::test]
    async fn missing_file_returns_none() {
        let dir = tempdir().unwrap();
        let store = FileUpdateStore::new(dir.path().to_owned());
        assert_eq!(store.load().await.unwrap(), None);
    }

    #[tokio::test]
    async fn saves_and_replaces_the_update_state() {
        let dir = tempdir().unwrap();
        let store = FileUpdateStore::new(dir.path().to_owned());
        let path = dir.path().join("update.json");
        let state = UpdateState::new(
            Some(AppVersion::parse("0.3.0").unwrap()),
            Some(AppVersion::parse("0.2.1").unwrap()),
        );
        for (state, data) in [
            (state, json!({"latest": "0.3.0", "announced": "0.2.1"})),
            (
                UpdateState::default(),
                json!({"latest": null, "announced": null}),
            ),
        ] {
            store.save(&state).await.unwrap();
            let file: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(file, json!({"version": 1, "data": data}));
            assert_eq!(store.load().await.unwrap(), Some(state));
        }
    }

    #[tokio::test]
    async fn ignores_unreadable_files_in_place() {
        let dir = tempdir().unwrap();
        let store = FileUpdateStore::new(dir.path().to_owned());
        let path = dir.path().join("update.json");
        for raw in [
            r#"{"version":2,"data":{"latest":"0.3.0","announced":null}}"#,
            r#"{"version":1,"data":{"latest":"0.3.0-rc.1","announced":null}}"#,
            r#"{"version":1,"data":{"latest":"0.3.0","announced":"invalid"}}"#,
            "invalid JSON",
        ] {
            fs::write(&path, raw).unwrap();
            assert_eq!(store.load().await.unwrap(), None);
            assert_eq!(fs::read_to_string(&path).unwrap(), raw);
            assert!(!path.with_added_extension("unreadable").exists());
        }
    }
}
