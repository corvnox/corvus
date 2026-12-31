// SPDX-License-Identifier: GPL-3.0-or-later

//! SshStore struct, directory resolution, profile lookup and name checks.

use std::path::{Path, PathBuf};

use corvnox_ssh::{Profile, load_profiles_from, profiles_dir};

use super::super::connect::{SshConnect, preview};
use super::super::error::SshError;

/// Maximum profile file size in bytes.
pub const MAX_PROFILE_BYTES: usize = 16 * 1024;
/// Maximum profile name length.
pub const MAX_PROFILE_NAME: usize = 64;

/// Profile storage rooted at a directory.
#[derive(Clone, Debug)]
pub struct SshStore {
    pub(super) dir: PathBuf,
}

impl SshStore {
    /// Resolves the directory from `CORVNOX_SSH_CONFIG` or user config.
    pub fn from_env() -> Result<Self, SshError> {
        let dir = profiles_dir().map_err(|error| SshError::Io(error.to_string()))?;
        Ok(Self { dir })
    }

    /// Builds a store rooted at an explicit directory.
    #[must_use]
    pub fn from_dir(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Profile directory path.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Loads a profile for connecting or preview.
    pub fn profile(&self, name: &str) -> Result<Profile, SshError> {
        validate_name(name)?;
        let profiles =
            load_profiles_from(&self.dir).map_err(|error| SshError::Io(error.to_string()))?;
        profiles
            .get(name)
            .cloned()
            .map_err(|_| SshError::NotFound(name.to_owned()))
    }

    /// Returns a strict connect preview for a named profile.
    pub fn connect_preview(&self, name: &str) -> Result<SshConnect, SshError> {
        preview(&self.profile(name)?)
    }

    pub(super) fn path_for(&self, name: &str) -> Result<PathBuf, SshError> {
        validate_name(name)?;
        Ok(self.dir.join(format!("{name}.toml")))
    }
}

/// Validates a profile name safe for use as a `*.toml` file stem.
pub fn validate_name(name: &str) -> Result<(), SshError> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(SshError::Invalid("empty profile name".into()));
    };
    let valid = name.len() <= MAX_PROFILE_NAME
        && first.is_ascii_alphanumeric()
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
    if valid {
        Ok(())
    } else {
        Err(SshError::Invalid("unsafe profile name".into()))
    }
}
