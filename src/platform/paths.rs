// SPDX-License-Identifier: GPL-3.0-or-later

//! Cross-platform config/state base directories (XDG, AppData, Application Support).

use std::path::PathBuf;

use super::{HostKind, host};

/// Returns the platform config base directory.
pub fn config_base() -> Result<PathBuf, String> {
    base_for(host(), DirKind::Config)
}

/// Returns the platform state base directory.
pub fn state_base() -> Result<PathBuf, String> {
    base_for(host(), DirKind::State)
}

#[derive(Clone, Copy)]
enum DirKind {
    Config,
    State,
}

fn base_for(kind: HostKind, dir: DirKind) -> Result<PathBuf, String> {
    match kind {
        HostKind::Linux => linux_base(dir),
        HostKind::Windows => windows_base(dir),
        HostKind::Macos => macos_base(dir),
    }
}

fn linux_base(dir: DirKind) -> Result<PathBuf, String> {
    let (variable, fallback) = match dir {
        DirKind::Config => ("XDG_CONFIG_HOME", ".config"),
        DirKind::State => ("XDG_STATE_HOME", ".local/state"),
    };
    if let Some(path) = env_absolute(variable) {
        return Ok(path);
    }
    let home = home_dir()?;
    Ok(home.join(fallback))
}

fn windows_base(dir: DirKind) -> Result<PathBuf, String> {
    let variable = match dir {
        DirKind::Config => "APPDATA",
        DirKind::State => "LOCALAPPDATA",
    };
    if let Some(path) = env_absolute(variable) {
        return Ok(path);
    }
    let profile = env_absolute("USERPROFILE")
        .ok_or_else(|| String::from("no APPDATA/USERPROFILE directory available"))?;
    Ok(profile.join(match dir {
        DirKind::Config => "AppData/Roaming",
        DirKind::State => "AppData/Local",
    }))
}

fn macos_base(_dir: DirKind) -> Result<PathBuf, String> {
    let home = home_dir()?;
    Ok(home.join("Library/Application Support"))
}

fn env_absolute(variable: &str) -> Option<PathBuf> {
    let value = std::env::var_os(variable)?;
    let path = PathBuf::from(value);
    if !path.as_os_str().is_empty() && path.is_absolute() {
        Some(path)
    } else {
        None
    }
}

fn home_dir() -> Result<PathBuf, String> {
    let home = env_absolute("HOME")
        .ok_or_else(|| String::from("no XDG base or HOME directory available"))?;
    Ok(home)
}
