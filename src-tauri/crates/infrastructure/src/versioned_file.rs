use grn_application::errors::StoreError;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs,
    io::{self, BufWriter, ErrorKind, Write},
    path::{Path, PathBuf},
};
use tokio::task::spawn_blocking;

pub const VERSION: u64 = 1;
pub type Invalid = Box<dyn std::error::Error + Send + Sync>;

#[derive(Deserialize)]
struct Header {
    version: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// Log a warning and report the file as missing.
    Ignore,
    /// Rename the file to `<name>.unreadable` first, replacing an earlier one.
    KeepAside,
}

pub async fn load<F: DeserializeOwned, R>(
    path: PathBuf,
    unreadable: Unreadable,
    convert: impl FnOnce(F) -> Result<R, Invalid>,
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
        if header.version != VERSION {
            return Err("unknown format version".into());
        }
        convert(serde_json::from_slice(&bytes)?)
    };
    match decode() {
        Ok(value) => Ok(Some(value)),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Ignoring unreadable file");
            if unreadable == Unreadable::KeepAside {
                let source = path.clone();
                let kept = path.with_added_extension("unreadable");
                if let Err(error) = spawn_blocking(move || fs::rename(source, kept))
                    .await
                    .map_err(failed)?
                {
                    tracing::warn!(path = %path.display(), %error, "Could not rename unreadable file");
                }
            }
            Ok(None)
        }
    }
}

pub(super) fn failed(error: impl std::fmt::Display) -> StoreError {
    StoreError::Failed(error.to_string())
}

pub(super) fn temporary_prefix(path: &Path) -> String {
    let file_name = path
        .file_name()
        .unwrap()
        .to_str()
        .expect("file names are UTF-8");
    format!(".{file_name}.")
}

pub async fn save<F: Serialize + Send + 'static>(path: PathBuf, file: F) -> Result<(), StoreError> {
    spawn_blocking(move || -> io::Result<()> {
        let dir = path.parent().expect("files have a directory");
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[derive(Serialize, Deserialize)]
    struct File {
        version: u64,
        value: u32,
    }

    #[tokio::test]
    async fn missing_file_returns_none() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("missing.json");
        let result = load(path, Unreadable::KeepAside, |file: File| Ok(file.value)).await;
        assert_eq!(result.unwrap(), None);
    }

    #[tokio::test]
    async fn ignore_leaves_unknown_versions_and_invalid_json_in_place() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("file.json");
        for raw in [r#"{"version":2,"value":42}"#, "invalid JSON"] {
            fs::write(&path, raw).unwrap();
            let result = load(
                path.clone(),
                Unreadable::Ignore,
                |file: File| Ok(file.value),
            )
            .await;
            assert_eq!(result.unwrap(), None);
            assert_eq!(fs::read_to_string(&path).unwrap(), raw);
            assert!(!path.with_added_extension("unreadable").exists());
        }
    }

    #[tokio::test]
    async fn keep_aside_renames_a_file_rejected_by_conversion() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("file.json");
        let raw = r#"{"version":1,"value":0}"#;
        fs::write(&path, raw).unwrap();
        let result = load(path.clone(), Unreadable::KeepAside, |_: File| {
            Err::<(), _>("invalid value".into())
        })
        .await;
        assert_eq!(result.unwrap(), None);
        assert!(!path.exists());
        assert_eq!(
            fs::read_to_string(dir.path().join("file.json.unreadable")).unwrap(),
            raw
        );
    }

    #[tokio::test]
    async fn saves_and_loads_a_versioned_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nested/file.json");
        let file = File {
            version: VERSION,
            value: 42,
        };
        save(path.clone(), file).await.unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{"version":1,"value":42}"#
        );
        let result = load(path, Unreadable::Ignore, |file: File| Ok(file.value)).await;
        assert_eq!(result.unwrap(), Some(42));
    }
}
