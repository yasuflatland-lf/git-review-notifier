use super::{Calls, Script};
use crate::{
    credentials::Credentials,
    errors::StoreError,
    ports::{CredentialStore, SettingsStore, SnapshotStore},
};
use async_trait::async_trait;
use pr_nudger_domain::{identity::Account, settings::Settings, tracking::TrackedPullRequests};
use std::{collections::HashMap, sync::Mutex};

type Values<T> = Mutex<HashMap<Account, T>>;

fn save<T: Clone>(
    values: &Values<T>,
    script: &Script<Result<(), StoreError>>,
    account: &Account,
    value: &T,
) -> Result<(), StoreError> {
    script.next().unwrap_or(Ok(()))?;
    values
        .lock()
        .unwrap()
        .insert(account.clone(), value.clone());
    Ok(())
}

fn load<T: Clone>(
    values: &Values<T>,
    script: &Script<Result<Option<T>, StoreError>>,
    account: &Account,
) -> Result<Option<T>, StoreError> {
    script
        .next()
        .unwrap_or_else(|| Ok(values.lock().unwrap().get(account).cloned()))
}

fn delete<T>(
    values: &Values<T>,
    script: &Script<Result<(), StoreError>>,
    account: &Account,
) -> Result<(), StoreError> {
    script.next().unwrap_or(Ok(()))?;
    values.lock().unwrap().remove(account);
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CredentialStoreCall {
    Save(Account, Credentials),
    Load(Account),
    Delete(Account),
    Replace(Account, Credentials, Credentials),
}

#[derive(Default)]
pub struct FakeCredentialStore {
    pub calls: Calls<CredentialStoreCall>,
    pub save: Script<Result<(), StoreError>>,
    pub load: Script<Result<Option<Credentials>, StoreError>>,
    pub delete: Script<Result<(), StoreError>>,
    pub replace: Script<Result<(), StoreError>>,
    values: Values<Credentials>,
}

#[async_trait]
impl CredentialStore for FakeCredentialStore {
    async fn save(&self, account: &Account, credentials: &Credentials) -> Result<(), StoreError> {
        self.calls.record(CredentialStoreCall::Save(
            account.clone(),
            credentials.clone(),
        ));
        save(&self.values, &self.save, account, credentials)
    }

    async fn load(&self, account: &Account) -> Result<Option<Credentials>, StoreError> {
        self.calls
            .record(CredentialStoreCall::Load(account.clone()));
        load(&self.values, &self.load, account)
    }

    async fn delete(&self, account: &Account) -> Result<(), StoreError> {
        self.calls
            .record(CredentialStoreCall::Delete(account.clone()));
        delete(&self.values, &self.delete, account)
    }

    async fn replace(
        &self,
        account: &Account,
        expected: &Credentials,
        credentials: &Credentials,
    ) -> Result<bool, StoreError> {
        self.calls.record(CredentialStoreCall::Replace(
            account.clone(),
            expected.clone(),
            credentials.clone(),
        ));
        self.replace.next().unwrap_or(Ok(()))?;
        let mut values = self.values.lock().unwrap();
        let unchanged = values.get(account) == Some(expected);
        if unchanged {
            values.insert(account.clone(), credentials.clone());
        }
        Ok(unchanged)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotStoreCall {
    Save(Box<TrackedPullRequests>),
    Delete(Account),
}

#[derive(Default)]
pub struct FakeSnapshotStore {
    pub calls: Calls<SnapshotStoreCall>,
    pub save: Script<Result<(), StoreError>>,
    pub load: Script<Result<Option<TrackedPullRequests>, StoreError>>,
    values: Values<TrackedPullRequests>,
}

#[async_trait]
impl SnapshotStore for FakeSnapshotStore {
    async fn save(&self, tracked: &TrackedPullRequests) -> Result<(), StoreError> {
        self.calls
            .record(SnapshotStoreCall::Save(Box::new(tracked.clone())));
        save(&self.values, &self.save, tracked.account(), tracked)
    }

    async fn load(&self, account: &Account) -> Result<Option<TrackedPullRequests>, StoreError> {
        load(&self.values, &self.load, account)
    }

    async fn delete(&self, account: &Account) -> Result<(), StoreError> {
        self.calls
            .record(SnapshotStoreCall::Delete(account.clone()));
        self.values.lock().unwrap().remove(account);
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsStoreCall {
    Save(Box<Settings>),
    Load(Account),
    SaveCurrentAccount(Option<Account>),
}

#[derive(Default)]
pub struct FakeSettingsStore {
    pub calls: Calls<SettingsStoreCall>,
    pub save: Script<Result<(), StoreError>>,
    pub load: Script<Result<Option<Settings>, StoreError>>,
    pub save_current_account: Script<Result<(), StoreError>>,
    pub load_current_account: Script<Result<Option<Account>, StoreError>>,
    values: Values<Settings>,
    current: Mutex<Option<Account>>,
}

#[async_trait]
impl SettingsStore for FakeSettingsStore {
    async fn save(&self, settings: &Settings) -> Result<(), StoreError> {
        self.calls
            .record(SettingsStoreCall::Save(Box::new(settings.clone())));
        save(&self.values, &self.save, settings.account(), settings)
    }

    async fn load(&self, account: &Account) -> Result<Option<Settings>, StoreError> {
        self.calls.record(SettingsStoreCall::Load(account.clone()));
        load(&self.values, &self.load, account)
    }

    async fn save_current_account(&self, account: Option<&Account>) -> Result<(), StoreError> {
        self.calls
            .record(SettingsStoreCall::SaveCurrentAccount(account.cloned()));
        self.save_current_account.next().unwrap_or(Ok(()))?;
        *self.current.lock().unwrap() = account.cloned();
        Ok(())
    }

    async fn load_current_account(&self) -> Result<Option<Account>, StoreError> {
        self.load_current_account
            .next()
            .unwrap_or_else(|| Ok(self.current.lock().unwrap().clone()))
    }
}
