use grn_application::errors::StoreError;
use grn_domain::identity::{Account, Host, Login};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fmt::Write,
    fs,
    io::{self, BufWriter, ErrorKind, Write as _},
    path::{Path, PathBuf},
};
use tokio::task::spawn_blocking;

pub type Invalid = Box<dyn std::error::Error + Send + Sync>;

#[derive(Deserialize)]
struct Header {
    version: u64,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// Log a warning and report the file as missing.
    Ignore,
    /// Rename the file to `<name>.unreadable` first, replacing an earlier one.
    KeepAside,
}

pub async fn load<T: DeserializeOwned, R>(
    version: u64,
    path: PathBuf,
    expected: Option<&Account>,
    unreadable: Unreadable,
    convert: impl FnOnce(Account, T) -> Result<R, Invalid>,
) -> Result<Option<R>, StoreError> {
    let source = path.clone();
    let bytes = spawn_blocking(move || fs::read(source))
        .await
        .map_err(failed)?;
    if matches!(&bytes, Err(e) if e.kind() == ErrorKind::NotFound) {
        return Ok(None);
    }
    let decode = || -> Result<R, Invalid> {
        let bytes = bytes?;
        let header: Header = serde_json::from_slice(&bytes)?;
        if header.version != version {
            return Err("unknown format version".into());
        }
        let file: AccountFile<T> = serde_json::from_slice(&bytes)?;
        let account = Account::new(Host::new(&file.host)?, Login::new(&file.login)?);
        if expected.is_some_and(|a| a != &account) {
            return Err("account mismatch".into());
        }
        convert(account, file.data)
    };
    match decode() {
        Ok(value) => Ok(Some(value)),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Ignoring unreadable account file");
            if unreadable == Unreadable::KeepAside {
                let source = path.clone();
                let kept = path.with_added_extension("unreadable");
                if let Err(error) = spawn_blocking(move || fs::rename(source, kept))
                    .await
                    .map_err(failed)?
                {
                    tracing::warn!(path = %path.display(), %error, "Could not rename unreadable account file");
                }
            }
            Ok(None)
        }
    }
}

fn failed(error: impl std::fmt::Display) -> StoreError {
    StoreError::Failed(error.to_string())
}

fn temporary_prefix(path: &Path) -> String {
    let file_name = path
        .file_name()
        .unwrap()
        .to_str()
        .expect("account file names are ASCII");
    format!(".{file_name}.")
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
    spawn_blocking(move || -> io::Result<()> {
        let dir = path.parent().expect("account files have a directory");
        fs::create_dir_all(dir)?;
        let mut temp = tempfile::Builder::new()
            .prefix(&temporary_prefix(&path))
            .tempfile_in(dir)?;
        {
            let mut writer = BufWriter::new(&mut temp);
            serde_json::to_writer(&mut writer, &file)?;
            writer.flush()?;
        }
        temp.as_file().sync_all()?;
        temp.persist(path)?;
        Ok(())
    })
    .await
    .map_err(failed)?
    .map_err(failed)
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
