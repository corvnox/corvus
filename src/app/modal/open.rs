// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal state helpers for opening SSH, theme, confirm and prompt dialogs.

use crate::config::ThemeConfig;
use crate::ssh::ProfileDocument;

use super::state::{ModalState, SshEditState, SshModalState, ThemeModalState};

/// Starts a new SSH profile edit form.
#[must_use]
pub fn new_ssh_edit() -> SshEditState {
    SshEditState {
        original: None,
        name: String::new(),
        doc: ProfileDocument::default(),
        focus: 0,
    }
}

/// Starts an edit form for an existing document.
#[must_use]
pub fn edit_ssh(name: &str, doc: ProfileDocument) -> SshEditState {
    SshEditState {
        original: Some(name.to_owned()),
        name: name.to_owned(),
        doc,
        focus: 0,
    }
}

/// Opens the SSH manager modal.
#[must_use]
pub fn ssh_modal() -> ModalState {
    ModalState::Ssh(SshModalState::default())
}

/// Opens the theme panel with a working copy for live preview.
#[must_use]
pub fn theme_modal(current: &ThemeConfig) -> ModalState {
    ModalState::Theme(ThemeModalState {
        original: current.clone(),
        working: current.clone(),
        focus: None,
        numeric_focus: None,
        collapsed: [false; 6],
        scroll: 0,
        error: None,
    })
}
