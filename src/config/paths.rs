// SPDX-License-Identifier: GPL-3.0-or-later

//! XDG config and state paths for Corvus (separate files).

use std::path::{Path, PathBuf};

use super::error::ConfigError;
use crate::platform;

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
    let base = platform::config_base().map_err(ConfigError::new)?;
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
    let base = platform::state_base().map_err(ConfigError::new)?;
    Ok(base.join("corvnox").join("corvus").join("state.toml"))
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
