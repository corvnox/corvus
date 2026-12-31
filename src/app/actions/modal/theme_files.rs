// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded theme TOML import/export through a 0600 atomic theme file.

use std::path::PathBuf;

use crate::app::modal::ModalState;
use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::theme::{MAX_THEME_TOML_BYTES, export_toml, import_toml};

pub(super) fn theme_import(app: &mut CorvusApp) {
    let path = theme_path(app);
    let error = match read_bounded(&path) {
        Ok(raw) => match import_toml(&raw) {
            Ok(theme) => {
                if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                    state.working = theme;
                    state.error = None;
                    state.focus = None;
                    state.numeric_focus = None;
                }
                app.notice = Some(app.tr(keys::layout::THEME_IMPORTED).to_owned());
                app.dirty = true;
                return;
            }
            Err(error) => error,
        },
        Err(error) => error,
    };
    let message = app.trf(keys::layout::THEME_IMPORT_FAILED, &[("error", &error)]);
    if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
        state.error = Some(message);
    }
    app.dirty = true;
}

pub(super) fn theme_export(app: &mut CorvusApp) {
    let Some(ModalState::Theme(state)) = app.modal.as_ref() else {
        return;
    };
    let path = theme_path(app);
    let result = export_toml(&state.working).and_then(|text| write_atomic(&path, &text));
    match result {
        Ok(()) => {
            let display = path.display().to_string();
            app.notice = Some(app.trf(keys::layout::THEME_EXPORTED, &[("path", &display)]));
        }
        Err(error) => {
            let message = app.trf(keys::layout::THEME_EXPORT_FAILED, &[("error", &error)]);
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.error = Some(message);
            }
        }
    }
    app.dirty = true;
}

fn theme_path(app: &CorvusApp) -> PathBuf {
    app.config_path
        .parent()
        .map(|dir| dir.join("corvus-theme.toml"))
        .unwrap_or_else(|| std::env::temp_dir().join("corvus-theme.toml"))
}

fn read_bounded(path: &std::path::Path) -> Result<String, String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(String::from("theme path is not a regular file"));
    }
    if metadata.len() > MAX_THEME_TOML_BYTES as u64 {
        return Err(String::from("theme file exceeds size limit"));
    }
    std::fs::read_to_string(path).map_err(|error| error.to_string())
}

fn write_atomic(path: &std::path::Path, text: &str) -> Result<(), String> {
    if text.len() > MAX_THEME_TOML_BYTES {
        return Err(String::from("theme file exceeds size limit"));
    }
    if let Ok(metadata) = std::fs::symlink_metadata(path)
        && (metadata.file_type().is_symlink() || !metadata.is_file())
    {
        return Err(String::from("theme path is not a regular file"));
    }
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&temp, text).map_err(|error| error.to_string())?;
    let _ = crate::platform::set_private(&temp);
    std::fs::rename(&temp, path).map_err(|error| error.to_string())
}
