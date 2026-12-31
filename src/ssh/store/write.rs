// SPDX-License-Identifier: GPL-3.0-or-later

//! Atomic profile writes, deletion and duplication.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

use super::super::document::ProfileDocument;
use super::super::error::SshError;
use super::model::SshStore;

impl SshStore {
    /// Validates and atomically writes a profile with mode `0600`.
    pub fn save(&self, name: &str, document: &ProfileDocument) -> Result<(), SshError> {
        validate_document(name, document)?;
        let path = self.path_for(name)?;
        let text = toml::to_string_pretty(document)
            .map_err(|error| SshError::Invalid(error.to_string()))?;
        fs::create_dir_all(&self.dir).map_err(|error| SshError::Io(error.to_string()))?;
        let temp = self
            .dir
            .join(format!(".{name}.toml.tmp.{}", std::process::id()));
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
            return Err(SshError::Io(error.to_string()));
        }
        if let Err(error) = fs::rename(&temp, &path) {
            let _ = fs::remove_file(&temp);
            return Err(SshError::Io(error.to_string()));
        }
        Ok(())
    }

    /// Deletes a named profile file.
    pub fn delete(&self, name: &str) -> Result<(), SshError> {
        let path = self.path_for(name)?;
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => Err(SshError::Invalid(
                "profile path is not a regular file".into(),
            )),
            Ok(_) => fs::remove_file(&path).map_err(|error| SshError::Io(error.to_string())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(SshError::Io(error.to_string())),
        }
    }

    /// Duplicates a profile document under a new validated name.
    pub fn duplicate(&self, source: &str, target: &str) -> Result<(), SshError> {
        let document = self.document(source)?;
        self.save(target, &document)
    }
}

fn validate_document(name: &str, document: &ProfileDocument) -> Result<(), SshError> {
    super::model::validate_name(name)?;
    let profile = document.to_profile(name);
    corvnox_ssh::build_args(&profile)
        .map(|_| ())
        .map_err(|error| SshError::Invalid(error.to_string()))
}
