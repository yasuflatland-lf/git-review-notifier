use async_trait::async_trait;
use keyring::{Entry, Error};
use pr_nudger_application::{
    credentials::{Credentials, LoginMethod, SecretToken},
    errors::StoreError,
    ports::CredentialStore,
};
use pr_nudger_domain::{identity::Account, settings::AccessScope, time::Timestamp};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, MutexGuard, PoisonError};

// Keep the service key stable so upgrades can read existing credentials.
const SERVICE: &str = "git-review-notifier";
const VERSION: u64 = 1;

/// Held for every write, so that `replace` compares and saves in one step.
static WRITES: Mutex<()> = Mutex::new(());

pub struct KeyringCredentialStore;

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Scope mirrors AccessScope { PrivateIncluded, PublicOnly }
}

pr_nudger_domain::mirror_enum! {
    #[derive(Serialize, Deserialize)]
    enum Method mirrors LoginMethod { DeviceFlow, PastedToken }
}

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

fn decode(account: &str, raw: &str) -> Option<Credentials> {
    // Serde errors can include field values, including tokens.
    const INVALID: &str = "missing or invalid fields";
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return invalid_payload(account, "not valid JSON");
    };
    match value.get("version").and_then(|v| v.as_u64()) {
        Some(VERSION) => {}
        Some(version) => {
            return invalid_payload(account, &format!("unsupported version {version}"));
        }
        None => return invalid_payload(account, INVALID),
    }
    // Decode the original text so duplicate fields are still rejected.
    match serde_json::from_str::<Payload>(raw) {
        Ok(p) => Some(Credentials {
            access_token: SecretToken::new(p.access_token),
            refresh_token: p.refresh_token.map(SecretToken::new),
            expires_at: p.expires_at.map(Timestamp::new),
            scope: p.scope.into(),
            method: p.method.into(),
        }),
        Err(_) => invalid_payload(account, INVALID),
    }
}

fn invalid_payload(account: &str, reason: &str) -> Option<Credentials> {
    tracing::warn!(account, reason, "Ignoring invalid credentials");
    None
}

fn read_credentials(
    account: &str,
    result: keyring::Result<String>,
) -> keyring::Result<Option<Credentials>> {
    match result {
        Ok(raw) => Ok(decode(account, &raw)),
        Err(Error::NoEntry) => Ok(None),
        Err(Error::BadEncoding(_)) => Ok(invalid_payload(account, "not UTF-8")),
        Err(e) => Err(e),
    }
}

fn access_error(error: &Error) -> StoreError {
    const MESSAGE: &str = "Cannot access credential store";
    // Only include diagnostics known to be free of secret bytes.
    StoreError::Failed(match error {
        Error::Ambiguous(items) => format!("{MESSAGE}: {} entries match", items.len()),
        Error::PlatformFailure(_)
        | Error::NoStorageAccess(_)
        | Error::NoDefaultStore
        | Error::BadStoreFormat(_)
        | Error::NotSupportedByStore(_)
        | Error::TooLong(..)
        | Error::Invalid(..) => format!("{MESSAGE}: {error}"),
        _ => MESSAGE.into(),
    })
}

fn initialization_error(status: &keyring::Result<()>) -> StoreError {
    let error = match status {
        Err(cause) => access_error(cause),
        Ok(()) => access_error(&Error::NoDefaultStore),
    };
    tracing::warn!(%error, "Credential store initialization failed");
    error
}

fn lock_writes() -> MutexGuard<'static, ()> {
    WRITES.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn access<T: Send + 'static>(
    account: &Account,
    operation: impl FnOnce(Entry, &str) -> keyring::Result<T> + Send + 'static,
) -> Result<T, StoreError> {
    let key = user(account);
    tokio::task::spawn_blocking(move || {
        let entry = Entry::new(SERVICE, &key).map_err(|error| match error {
            Error::NoDefaultStore => initialization_error(Entry::store_status()),
            _ => access_error(&error),
        })?;
        operation(entry, &key).map_err(|e| access_error(&e))
    })
    .await
    .map_err(|_| StoreError::Failed("Credential store task failed".into()))?
}

#[async_trait]
impl CredentialStore for KeyringCredentialStore {
    async fn save(&self, account: &Account, credentials: &Credentials) -> Result<(), StoreError> {
        let raw = encode(credentials)?;
        access(account, move |entry, _| {
            let _writing = lock_writes();
            entry.set_password(&raw)
        })
        .await
    }
    async fn load(&self, account: &Account) -> Result<Option<Credentials>, StoreError> {
        access(account, |entry, key| {
            read_credentials(key, entry.get_password())
        })
        .await
    }
    async fn delete(&self, account: &Account) -> Result<(), StoreError> {
        access(account, |entry, _| {
            let _writing = lock_writes();
            match entry.delete_credential() {
                Err(Error::NoEntry) => Ok(()),
                result => result,
            }
        })
        .await
    }
    async fn replace(
        &self,
        account: &Account,
        expected: &Credentials,
        credentials: &Credentials,
    ) -> Result<bool, StoreError> {
        let raw = encode(credentials)?;
        let expected = expected.clone();
        access(account, move |entry, key| {
            let _writing = lock_writes();
            if read_credentials(key, entry.get_password())?.as_ref() != Some(&expected) {
                return Ok(false);
            }
            entry.set_password(&raw).map(|()| true)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_nudger_domain::identity::{Host, Login};
    use proptest::{option, prelude::*, sample::select, string::string_regex};

    proptest! {
        #![proptest_config(crate::proptest_config::config(256))]

        #[test]
        fn credentials_round_trip_through_their_stored_text(
            access in string_regex("\\PC{1,16}").unwrap(),
            refresh in option::of(string_regex("\\PC{1,16}").unwrap()),
            expires_at in option::of(any::<i64>()),
            scope in select(&[AccessScope::PrivateIncluded, AccessScope::PublicOnly]),
            method in select(&[LoginMethod::DeviceFlow, LoginMethod::PastedToken]),
        ) {
            let key = user(&account("octocat"));
            let credentials = Credentials {
                access_token: SecretToken::new(access),
                refresh_token: refresh.map(SecretToken::new),
                expires_at: expires_at.map(Timestamp::new),
                scope,
                method,
            };
            prop_assert_eq!(decode(&key, &encode(&credentials).unwrap()), Some(credentials));
        }
    }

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
                access_error(&error),
                StoreError::Failed("Cannot access credential store".into())
            );
        }
    }

    #[test]
    fn access_errors_preserve_safe_causes() {
        for error in [
            Error::NoStorageAccess("keychain locked".into()),
            Error::BadStoreFormat("bad header".into()),
            Error::NotSupportedByStore("unsupported operation".into()),
        ] {
            assert_eq!(
                access_error(&error),
                StoreError::Failed(format!("Cannot access credential store: {error}"))
            );
        }
        assert_eq!(
            access_error(&Error::Ambiguous(vec![])),
            StoreError::Failed("Cannot access credential store: 0 entries match".into())
        );
    }

    #[test]
    fn both_login_methods_load_version_one() {
        let key = user(&account("octocat"));
        for (raw, expected) in [
            (
                r#"{"version":1,"access_token":"test-access","refresh_token":"test-refresh",
                "expires_at":123456789,"scope":"PrivateIncluded","method":"DeviceFlow"}"#,
                credentials(),
            ),
            (
                r#"{"version":1,"access_token":"test-pasted","refresh_token":null,
                "expires_at":null,"scope":"PublicOnly","method":"PastedToken"}"#,
                Credentials {
                    access_token: SecretToken::new("test-pasted".into()),
                    refresh_token: None,
                    expires_at: None,
                    scope: AccessScope::PublicOnly,
                    method: LoginMethod::PastedToken,
                },
            ),
        ] {
            assert_eq!(decode(&key, raw), Some(expected));
        }
    }

    #[test]
    fn warnings_report_safe_causes_without_secrets() {
        let log = tempfile::NamedTempFile::new().unwrap();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_writer(log.reopen().unwrap())
            .finish();
        let _guard = tracing::subscriber::set_default(subscriber);
        let cause = Error::NoStorageAccess("keychain locked".into());
        let StoreError::Failed(message) = initialization_error(&Err(cause));
        assert!(message.contains("keychain locked"));
        let secret = Error::BadDataFormat(b"test-secret".to_vec(), "test-secret".into());
        assert_eq!(
            initialization_error(&Err(secret)),
            StoreError::Failed("Cannot access credential store".into())
        );

        let key = user(&account("octocat"));
        for (result, reason) in [
            (
                Ok(r#"{"access_token":"test-secret""#.into()),
                "not valid JSON",
            ),
            (
                Ok(r#"{"version":99,"new_field":"test-secret"}"#.into()),
                "unsupported version 99",
            ),
            (
                Ok(r#"{"access_token":"test-secret"}"#.into()),
                "missing or invalid fields",
            ),
            (
                Ok(r#"{"version":1,"method":"test-secret"}"#.into()),
                "missing or invalid fields",
            ),
            (
                Err(Error::BadEncoding(b"test-secret".to_vec())),
                "not UTF-8",
            ),
        ] {
            assert_eq!(read_credentials(&key, result).unwrap(), None);
            let warnings = std::fs::read_to_string(log.path()).unwrap();
            let last = warnings.lines().last().unwrap();
            assert!(
                last.contains("github.com/octocat") && last.contains(reason),
                "{last}"
            );
        }
        let warnings = std::fs::read_to_string(log.path()).unwrap();
        assert_eq!(warnings.matches("WARN").count(), 7);
        assert!(warnings.contains("keychain locked"));
        assert!(!warnings.contains("test-secret"));
    }

    #[tokio::test]
    #[ignore = "Requires access to the real OS credential store"]
    async fn keyring_round_trip() {
        let store = KeyringCredentialStore;
        let account = account(&format!("pr-nudger-keyring-test-{}", std::process::id()));
        let expected = credentials();
        store.save(&account, &expected).await.unwrap();
        let loaded = store.load(&account).await;
        let newer = Credentials {
            access_token: SecretToken::new("test-newer".into()),
            ..expected.clone()
        };
        let replaced = store.replace(&account, &expected, &newer).await;
        let stale = store.replace(&account, &expected, &expected).await;
        let kept = store.load(&account).await;
        store.delete(&account).await.unwrap();
        let after_delete = store.replace(&account, &newer, &expected).await;
        assert_eq!(replaced, Ok(true));
        assert_eq!(stale, Ok(false));
        assert_eq!(kept, Ok(Some(newer)));
        assert_eq!(after_delete, Ok(false));
        assert_eq!(loaded.unwrap(), Some(expected));
        assert_eq!(store.load(&account).await.unwrap(), None);
        store.delete(&account).await.unwrap();
    }
}
