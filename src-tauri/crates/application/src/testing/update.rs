use super::{Calls, Script};
use crate::{
    errors::{StoreError, UpdateCheckError},
    ports::{LatestVersionSource, UpdateStore},
};
use async_trait::async_trait;
use pr_nudger_domain::update::{AppVersion, UpdateState};
use std::sync::Mutex;

#[derive(Default)]
pub struct FakeLatestVersionSource {
    pub calls: Calls<()>,
    pub latest: Script<Result<AppVersion, UpdateCheckError>>,
}

#[async_trait]
impl LatestVersionSource for FakeLatestVersionSource {
    async fn latest(&self) -> Result<AppVersion, UpdateCheckError> {
        self.calls.record(());
        self.latest
            .next()
            .unwrap_or(Err(UpdateCheckError::Unavailable))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStoreCall {
    Save(UpdateState),
    Load,
}

#[derive(Default)]
pub struct FakeUpdateStore {
    pub calls: Calls<UpdateStoreCall>,
    pub save: Script<Result<(), StoreError>>,
    pub load: Script<Result<Option<UpdateState>, StoreError>>,
    state: Mutex<Option<UpdateState>>,
}

#[async_trait]
impl UpdateStore for FakeUpdateStore {
    async fn save(&self, state: &UpdateState) -> Result<(), StoreError> {
        self.calls.record(UpdateStoreCall::Save(state.clone()));
        self.save.next().unwrap_or(Ok(()))?;
        *self.state.lock().unwrap() = Some(state.clone());
        Ok(())
    }

    async fn load(&self) -> Result<Option<UpdateState>, StoreError> {
        self.calls.record(UpdateStoreCall::Load);
        self.load
            .next()
            .unwrap_or_else(|| Ok(self.state.lock().unwrap().clone()))
    }
}
