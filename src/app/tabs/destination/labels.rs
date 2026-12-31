// SPDX-License-Identifier: GPL-3.0-or-later

//! Titles for externally opened terminals.

use crate::i18n::{keys, text};
use crate::model::sanitize::sanitize_or;
use crate::model::tab::MAX_TITLE_CHARS;

use super::super::super::state::CorvusApp;

pub(super) fn folder_label(path: &std::path::Path) -> String {
    let shell = text(crate::i18n::Language::En, keys::messages::TERMINAL_SHELL);
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| sanitize_or(name, MAX_TITLE_CHARS, shell))
        .unwrap_or_else(|| shell.to_owned())
}

pub(super) fn ssh_label(app: &CorvusApp, name: &str) -> String {
    app.ssh
        .find(name)
        .map(|view| view.label().to_owned())
        .unwrap_or_else(|| name.to_owned())
}
