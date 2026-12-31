// SPDX-License-Identifier: GPL-3.0-or-later

//! Atomic `0600` TOML config persistence.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use super::error::ConfigError;
use super::load::MAX_CONFIG_BYTES;
use super::schema::CorvusConfig;

/// Serializes and atomically writes config with `0600` permissions.
pub fn save_atomic(path: &Path, config: &CorvusConfig) -> Result<(), ConfigError> {
    config.validate()?;
    let text = toml::to_string_pretty(config)
        .map_err(|error| ConfigError::new(format!("serialize failed: {error}")))?;
    if text.len() > MAX_CONFIG_BYTES {
        return Err(ConfigError::new("serialized config exceeds size limit"));
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| ConfigError::new(format!("create dir failed: {error}")))?;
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
        return Err(ConfigError::new(format!("write failed: {error}")));
    }
    if let Err(error) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(ConfigError::new(format!("rename failed: {error}")));
    }
    Ok(())
}

fn temp_path(path: &Path) -> std::path::PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("config.toml");
    path.with_file_name(format!(".{name}.tmp.{}", std::process::id()))
}
