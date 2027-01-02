// SPDX-License-Identifier: GPL-3.0-or-later

//! Native folder/file picker adapter boundary with safe fallback.

use std::path::PathBuf;
use std::process::Command;

/// File/folder picker adapter contract.
pub trait FileDialog {
    /// Picks a folder; `Ok(None)` means no native picker is available.
    fn pick_folder(&self) -> Result<Option<PathBuf>, String>;
    /// Picks a file; `Ok(None)` means no native picker is available.
    fn pick_file(&self) -> Result<Option<PathBuf>, String>;
}

/// System dialog adapter using an external picker program when configured.
pub struct SystemDialog {
    program: Option<String>,
}

impl SystemDialog {
    /// Builds the adapter from `CORVUS_DIALOG_BIN` (test/portal integration seam).
    #[must_use]
    pub fn from_env() -> Self {
        let program = std::env::var("CORVUS_DIALOG_BIN")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        Self { program }
    }
}

impl FileDialog for SystemDialog {
    fn pick_folder(&self) -> Result<Option<PathBuf>, String> {
        run_picker(self.program.as_deref(), "--folder")
    }

    fn pick_file(&self) -> Result<Option<PathBuf>, String> {
        run_picker(self.program.as_deref(), "--file")
    }
}

fn run_picker(program: Option<&str>, mode: &str) -> Result<Option<PathBuf>, String> {
    let Some(program) = program else {
        return Ok(None);
    };
    let output = Command::new(program)
        .arg(mode)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Ok(None);
    }
    let raw = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return Ok(None);
    }
    Ok(Some(PathBuf::from(raw)))
}
