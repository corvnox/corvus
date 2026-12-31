// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal state helpers for opening SSH, theme, confirm and prompt dialogs.

use crate::config::ThemeConfig;
use crate::model::ids::{TabId, WorkspaceId};
use crate::model::sanitize::sanitize_or;
use crate::ssh::ProfileDocument;

use super::state::{
    ConfirmAction, ConfirmState, ModalState, PromptPurpose, PromptState, SshEditState,
    SshModalState, ThemeModalState,
};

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
        error: None,
    })
}

/// Opens a generic confirmation dialog.
#[must_use]
pub fn confirm_modal(
    title: &str,
    body: &str,
    preview: Option<String>,
    action: ConfirmAction,
) -> ModalState {
    ModalState::Confirm(ConfirmState {
        title: sanitize_or(title, 80, "Confirmar"),
        body: sanitize_or(body, 400, ""),
        preview,
        action,
    })
}

/// Opens a rename-workspace prompt.
#[must_use]
pub fn rename_workspace_prompt(workspace: WorkspaceId, current: &str) -> ModalState {
    ModalState::Prompt(PromptState {
        title: "Renombrar workspace".to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::RenameWorkspace(workspace),
    })
}

/// Opens a rename-tab prompt.
#[must_use]
pub fn rename_prompt(tab: TabId, current: &str) -> ModalState {
    ModalState::Prompt(PromptState {
        title: "Renombrar pestaña".to_owned(),
        value: current.to_owned(),
        purpose: PromptPurpose::RenameTab(tab),
    })
}
