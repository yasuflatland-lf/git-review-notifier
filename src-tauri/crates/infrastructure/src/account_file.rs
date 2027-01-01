use crate::versioned_file::{self, failed, temporary_prefix};
pub use crate::versioned_file::{Invalid, Unreadable};
use pr_nudger_application::errors::StoreError;
use pr_nudger_domain::identity::{Account, Host, Login};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fmt::Write,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};
use tokio::task::spawn_blocking;

#[derive(Serialize, Deserialize)]
struct AccountFile<T> {
    version: u64,
    host: String,
    login: String,
    data: T,
}

pub fn path(dir: &Path, kind: &str, account: &Account) -> PathBuf {
    // The separator cannot occur in either encoded part, even on case-insensitive volumes.
    fn encode(value: &str, host: bool) -> String {
        let mut result = String::new();
        for b in value.bytes() {
            if b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || (host && b == b'.') {
                result.push(char::from(b));
            } else {
                write!(result, "%{b:02x}").unwrap();
            }
        }
        result
    }
    dir.join(format!(
        "{kind}-{}_{}.json",
        encode(account.host().as_str(), true),
        encode(account.login().as_str(), false)
    ))
}

pub async fn load<T: DeserializeOwned, R>(
    version: u64,
    path: PathBuf,
    expected: Option<&Account>,
    unreadable: Unreadable,
    convert: impl FnOnce(Account, T) -> Result<R, Invalid>,
) -> Result<Option<R>, StoreError> {
    versioned_file::load(version, path, unreadable, |file: AccountFile<T>| {
        let account = Account::new(Host::new(&file.host)?, Login::new(&file.login)?);
        if expected.is_some_and(|a| a != &account) {
            return Err("account mismatch".into());
        }
        convert(account, file.data)
    })
    .await
}

pub async fn save<T: Serialize + Send + 'static>(
    version: u64,
    path: PathBuf,
    account: &Account,
    data: T,
) -> Result<(), StoreError> {
    let file = AccountFile {
        version,
        host: account.host().as_str().into(),
        login: account.login().as_str().into(),
        data,
    };
    versioned_file::save(path, file).await
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

pub async fn delete(path: PathBuf) -> Result<(), StoreError> {
    spawn_blocking(move || -> io::Result<()> {
        remove_if_present(&path)?;
        let dir = path.parent().expect("account files have a directory");
        let entries = match fs::read_dir(dir) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            result => result?,
        };
        let prefix = temporary_prefix(&path);
        for entry in entries {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                remove_if_present(&entry.path())?;
            }
        }
        Ok(())
    })
    .await
    .map_err(failed)?
    .map_err(failed)
}
