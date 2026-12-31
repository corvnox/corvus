// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded atomic `0600` state file load/save.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use super::error::StateError;
use super::model::PersistedState;

/// Maximum state file size in bytes.
pub const MAX_STATE_BYTES: usize = 256 * 1024;

/// Loads persisted state from `path`; missing files return `None`.
pub fn load(path: &Path) -> Result<Option<PersistedState>, StateError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(StateError::Io(error.to_string())),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(StateError::Invalid(
            "state path must be a regular file".into(),
        ));
    }
    if usize::try_from(metadata.len()).unwrap_or(usize::MAX) > MAX_STATE_BYTES {
        return Err(StateError::TooLarge);
    }
    let bytes = fs::read(path).map_err(|error| StateError::Io(error.to_string()))?;
    if bytes.len() > MAX_STATE_BYTES {
        return Err(StateError::TooLarge);
    }
    let text =
        String::from_utf8(bytes).map_err(|_| StateError::Invalid("state is not UTF-8".into()))?;
    let state: PersistedState =
        toml::from_str(&text).map_err(|error| StateError::Invalid(error.message().to_string()))?;
    Ok(Some(state))
}

/// Saves state atomically with `0600` permissions.
pub fn save(path: &Path, state: &PersistedState) -> Result<(), StateError> {
    let text = toml::to_string_pretty(state)
        .map_err(|error| StateError::Invalid(format!("serialize failed: {error}")))?;
    if text.len() > MAX_STATE_BYTES {
        return Err(StateError::TooLarge);
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| StateError::Io(error.to_string()))?;
    }
    let temp = temp_path(path);
    let write = || -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        Ok(())
    };
    if let Err(error) = write() {
        let _ = fs::remove_file(&temp);
        return Err(StateError::Io(error.to_string()));
    }
    if let Err(error) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(StateError::Io(error.to_string()));
    }
    Ok(())
}

fn temp_path(path: &Path) -> std::path::PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("state.toml");
    path.with_file_name(format!(".{name}.tmp.{}", std::process::id()))
}
