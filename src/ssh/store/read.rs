// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded reading and parsing of one profile document.

use std::fs;
use std::path::Path;

use super::super::document::ProfileDocument;
use super::super::error::SshError;
use super::model::{MAX_PROFILE_BYTES, SshStore};

impl SshStore {
    /// Loads the editable document for a named profile.
    pub fn document(&self, name: &str) -> Result<ProfileDocument, SshError> {
        let path = self.path_for(name)?;
        let text = read_bounded(&path)?;
        toml::from_str(&text).map_err(|error| SshError::Invalid(error.message().to_string()))
    }
}

pub(super) fn read_bounded(path: &Path) -> Result<String, SshError> {
    let meta = fs::symlink_metadata(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            SshError::NotFound(String::new())
        } else {
            SshError::Io(error.to_string())
        }
    })?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(SshError::Invalid(
            "profile path is not a regular file".into(),
        ));
    }
    if usize::try_from(meta.len()).unwrap_or(usize::MAX) > MAX_PROFILE_BYTES {
        return Err(SshError::Invalid("profile file too large".into()));
    }
    let bytes = fs::read(path).map_err(|error| SshError::Io(error.to_string()))?;
    String::from_utf8(bytes).map_err(|_| SshError::Invalid("profile is not UTF-8".into()))
}
