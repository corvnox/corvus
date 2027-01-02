// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmed system application open adapter.

use std::path::Path;
use std::process::{Command, Stdio};

/// Opens a regular file with the host default application after confirmation.
pub fn open_with_system(path: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("not a regular file".into());
    }
    let canonical = std::fs::canonicalize(path).map_err(|error| error.to_string())?;
    let program = std::env::var("CORVUS_OPEN_BIN")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(default_program);
    Command::new(program)
        .arg(&canonical)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn default_program() -> String {
    if cfg!(target_os = "macos") {
        String::from("open")
    } else if cfg!(target_os = "windows") {
        String::from("explorer")
    } else {
        String::from("xdg-open")
    }
}
