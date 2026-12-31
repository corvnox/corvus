// SPDX-License-Identifier: GPL-3.0-or-later

//! Atomic `0600` export file writing.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use crate::error::CorvusError;

use super::text::MAX_EXPORT_BYTES;

/// Writes exported text atomically with `0600` permissions.
pub fn save_export(path: &Path, text: &str) -> Result<(), CorvusError> {
    if text.len() > MAX_EXPORT_BYTES + 64 {
        return Err(CorvusError::State("export exceeds size limit".into()));
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| CorvusError::State(error.to_string()))?;
    }
    let temp = path.with_file_name(format!(
        ".{}.tmp.{}",
        path.file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("export"),
        std::process::id()
    ));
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
        return Err(CorvusError::State(error.to_string()));
    }
    if let Err(error) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(CorvusError::State(error.to_string()));
    }
    Ok(())
}
