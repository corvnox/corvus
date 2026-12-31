// SPDX-License-Identifier: GPL-3.0-or-later

//! XDG config and state paths for Corvus (separate files).

use std::path::{Path, PathBuf};

use super::error::ConfigError;

/// Resolves the Corvus config file path.
///
/// Precedence: explicit path, `CORVUS_CONFIG`, `$XDG_CONFIG_HOME/corvnox/corvus/config.toml`,
/// then `$HOME/.config/corvnox/corvus/config.toml`.
pub fn config_path(explicit: Option<&Path>) -> Result<PathBuf, ConfigError> {
    if let Some(path) = explicit {
        return checked_path(path);
    }
    if let Some(env) = std::env::var_os("CORVUS_CONFIG")
        && !env.is_empty()
    {
        return checked_path(Path::new(&env));
    }
    let base = xdg_base("XDG_CONFIG_HOME", ".config")?;
    Ok(base.join("corvnox").join("corvus").join("config.toml"))
}

/// Resolves the separate Corvus state file path.
///
/// Precedence: explicit path, `CORVUS_STATE`, `$XDG_STATE_HOME/corvnox/corvus/state.toml`,
/// then `$HOME/.local/state/corvnox/corvus/state.toml`.
pub fn state_path(explicit: Option<&Path>) -> Result<PathBuf, ConfigError> {
    if let Some(path) = explicit {
        return checked_path(path);
    }
    if let Some(env) = std::env::var_os("CORVUS_STATE")
        && !env.is_empty()
    {
        return checked_path(Path::new(&env));
    }
    let base = xdg_base("XDG_STATE_HOME", ".local/state")?;
    Ok(base.join("corvnox").join("corvus").join("state.toml"))
}

fn xdg_base(variable: &str, fallback: &str) -> Result<PathBuf, ConfigError> {
    if let Some(value) = std::env::var_os(variable) {
        let path = PathBuf::from(value);
        if !path.as_os_str().is_empty() && path.is_absolute() {
            return Ok(path);
        }
    }
    let home = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ConfigError::new("no XDG base or HOME directory available"))?;
    let home = PathBuf::from(home);
    if !home.is_absolute() {
        return Err(ConfigError::new("HOME must be an absolute path"));
    }
    Ok(home.join(fallback))
}

fn checked_path(path: &Path) -> Result<PathBuf, ConfigError> {
    let raw = path
        .to_str()
        .ok_or_else(|| ConfigError::new("path is not valid UTF-8"))?;
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return Err(ConfigError::new("invalid path"));
    }
    Ok(path.to_path_buf())
}

/// Config directory derived from a config file path.
#[must_use]
pub fn parent_dir(path: &Path) -> Option<&Path> {
    path.parent()
}
