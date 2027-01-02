// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke workspace setup and local folder path validation.

use std::path::PathBuf;

use crate::app::state::CorvusApp;
use crate::i18n::{Language, format, keys, text};

impl CorvusApp {
    pub(super) fn setup_smoke(&mut self) {
        crate::app::smoke::setup_smoke(self);
    }
}

/// Canonicalizes and validates a local folder path with localized errors.
pub fn open_folder(path: &std::path::Path, lang: Language) -> Result<PathBuf, String> {
    let raw = path
        .to_str()
        .ok_or_else(|| text(lang, keys::messages::ERROR_PATH_NON_UTF8).to_owned())?;
    if raw.is_empty() || raw.len() > 4096 || raw.chars().any(char::is_control) {
        return Err(text(lang, keys::notice::NOTICE_INVALID_PATH).to_owned());
    }
    let canonical = std::fs::canonicalize(path).map_err(|_| {
        format(
            lang,
            keys::messages::ERROR_FOLDER_NOT_FOUND,
            &[("path", raw)],
        )
    })?;
    let metadata = std::fs::metadata(&canonical)
        .map_err(|_| text(lang, keys::messages::ERROR_FOLDER_UNREADABLE).to_owned())?;
    if !metadata.is_dir() {
        return Err(text(lang, keys::messages::ERROR_NOT_FOLDER).to_owned());
    }
    Ok(canonical)
}
