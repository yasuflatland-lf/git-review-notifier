use async_trait::async_trait;
use grn_application::{
    credentials::{Credentials, LoginMethod, SecretToken},
    errors::StoreError,
    ports::CredentialStore,
};
use grn_domain::{identity::Account, settings::AccessScope, time::Timestamp};
use keyring::{Entry, Error};
use serde::{Deserialize, Serialize};

const SERVICE: &str = "git-review-notifier";
const VERSION: u64 = 1;

#[derive(Default)]
pub struct KeyringCredentialStore;

impl KeyringCredentialStore {
    pub fn new() -> Self {
        Self
    }
}

stored_enum!(Scope, AccessScope, PrivateIncluded, PublicOnly);
stored_enum!(Method, LoginMethod, DeviceFlow, PastedToken);

#[derive(Serialize, Deserialize)]
struct Payload {
    version: u64,
    access_token: String,
    refresh_token: Option<String>,
    expires_at: Option<i64>,
    scope: Scope,
    method: Method,
}

fn user(account: &Account) -> String {
    format!("{}/{}", account.host().as_str(), account.login().as_str())
}

fn encode(credentials: &Credentials) -> Result<String, StoreError> {
    serde_json::to_string(&Payload {
        version: VERSION,
        access_token: credentials.access_token.expose().into(),
        refresh_token: credentials
            .refresh_token
            .as_ref()
            .map(|t| t.expose().into()),
        expires_at: credentials.expires_at.map(|t| t.millis()),
        scope: (&credentials.scope).into(),
        method: (&credentials.method).into(),
    })
    .map_err(|_| StoreError::Failed("Cannot encode credentials".into()))
}

fn decode(raw: &str) -> Option<Credentials> {
    // Both serde and keyring diagnostics can include secret bytes.
    match serde_json::from_str::<Payload>(raw) {
        Ok(p) if p.version == VERSION => Some(Credentials {
            access_token: SecretToken::new(p.access_token),
            refresh_token: p.refresh_token.map(SecretToken::new),
            expires_at: p.expires_at.map(Timestamp::new),
            scope: p.scope.into(),
            method: p.method.into(),
        }),
        _ => invalid_payload(),
    }
}

fn invalid_payload() -> Option<Credentials> {
    tracing::warn!("Ignoring invalid or unsupported credentials");
    None
}

fn access_error(error: Error) -> StoreError {
    const MESSAGE: &str = "Cannot access credential store";
    // Only include diagnostics known to be free of secret bytes.
    StoreError::Failed(match error {
        Error::PlatformFailure(_)
        | Error::NoStorageAccess(_)
        | Error::NoDefaultStore
        | Error::TooLong(..)
        | Error::Invalid(..) => format!("{MESSAGE}: {error}"),
        _ => MESSAGE.into(),
    })
}

async fn access<T: Send + 'static>(
    account: &Account,
    operation: impl FnOnce(Entry) -> keyring::Result<T> + Send + 'static,
) -> Result<T, StoreError> {
    let key = user(account);
    tokio::task::spawn_blocking(move || operation(Entry::new(SERVICE, &key)?))
        .await
        .map_err(|_| StoreError::Failed("Credential store task failed".into()))?
        .map_err(access_error)
}

#[async_trait]
impl CredentialStore for KeyringCredentialStore {
    async fn save(&self, account: &Account, credentials: &Credentials) -> Result<(), StoreError> {
        let raw = encode(credentials)?;
        access(account, move |entry| entry.set_password(&raw)).await
    }
    async fn load(&self, account: &Account) -> Result<Option<Credentials>, StoreError> {
        access(account, |entry| match entry.get_password() {
            Ok(raw) => Ok(decode(&raw)),
            Err(Error::NoEntry) => Ok(None),
            Err(Error::BadEncoding(_)) => Ok(invalid_payload()),
            Err(e) => Err(e),
        })
        .await
    }
    async fn delete(&self, account: &Account) -> Result<(), StoreError> {
        access(account, |entry| match entry.delete_credential() {
            Err(Error::NoEntry) => Ok(()),
            result => result,
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use grn_domain::identity::{Host, Login};

    fn account(name: &str) -> Account {
        Account::new(Host::new("github.com").unwrap(), Login::new(name).unwrap())
    }

    fn credentials() -> Credentials {
        Credentials {
            access_token: SecretToken::new("test-access".into()),
            refresh_token: Some(SecretToken::new("test-refresh".into())),
            expires_at: Some(Timestamp::new(123456789)),
            scope: AccessScope::PrivateIncluded,
            method: LoginMethod::DeviceFlow,
        }
    }

    #[test]
    fn access_errors_hide_secret_data() {
        let secret = b"test-secret";
        for error in [
            Error::BadEncoding(secret.to_vec()),
            Error::BadDataFormat(secret.to_vec(), "test-secret".into()),
        ] {
            assert_eq!(
                access_error(error),
                StoreError::Failed("Cannot access credential store".into())
            );
        }
    }

    #[test]
    fn access_errors_preserve_storage_access_cause() {
        let error = Error::NoStorageAccess("keychain locked".into());
        let StoreError::Failed(message) = access_error(error);
        assert!(message.contains("keychain locked"));
    }

    #[test]
    fn key_includes_host_and_login() {
        assert_eq!(user(&account("octocat")), "github.com/octocat");
    }

    #[test]
    fn both_login_methods_round_trip() {
        for expected in [
            credentials(),
            Credentials {
                access_token: SecretToken::new("test-pasted".into()),
                refresh_token: None,
                expires_at: None,
                scope: AccessScope::PublicOnly,
                method: LoginMethod::PastedToken,
            },
        ] {
            assert_eq!(decode(&encode(&expected).unwrap()), Some(expected));
        }
    }

    #[test]
    fn invalid_and_unsupported_payloads_are_ignored() {
        assert_eq!(decode("{"), None);
        let mut value: serde_json::Value =
            serde_json::from_str(&encode(&credentials()).unwrap()).unwrap();
        value["version"] = 99.into();
        assert_eq!(decode(&value.to_string()), None);
        value["version"] = VERSION.into();
        value["method"] = "invalid".into();
        assert_eq!(decode(&value.to_string()), None);
    }

    #[tokio::test]
    #[ignore = "Requires access to the real OS credential store"]
    async fn keyring_round_trip() {
        let store = KeyringCredentialStore::new();
        let account = account(&format!("grn-keyring-test-{}", std::process::id()));
        let expected = credentials();
        store.save(&account, &expected).await.unwrap();
        let loaded = store.load(&account).await;
        store.delete(&account).await.unwrap();
        assert_eq!(loaded.unwrap(), Some(expected));
        assert_eq!(store.load(&account).await.unwrap(), None);
        store.delete(&account).await.unwrap();
    }
}
