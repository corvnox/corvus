// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal submit, toggle and tab-focus key handling.

use crate::app::modal::{ModalState, PromptPurpose, ssh_field_value, ssh_set_field};
use crate::app::state::CorvusApp;

/// Submits the open prompt modal, applying its purpose.
pub(super) fn submit_prompt(app: &mut CorvusApp) {
    let Some(ModalState::Prompt(state)) = app.modal.take() else {
        return;
    };
    match state.purpose {
        PromptPurpose::RenameWorkspace(workspace) => {
            app.rename_workspace(workspace, &state.value);
        }
        PromptPurpose::RenameTab(tab) => app.rename_tab(tab, &state.value),
        PromptPurpose::WorkspaceAccent(workspace) => {
            app.set_workspace_accent(workspace, &state.value);
        }
        PromptPurpose::SaveLayout(workspace) => {
            app.save_workspace_layout(workspace, &state.value);
        }
        PromptPurpose::RestoreLayout(workspace) => {
            app.restore_workspace_layout(workspace, &state.value);
        }
        PromptPurpose::DeleteLayout(workspace) => {
            app.delete_workspace_layout(workspace, &state.value);
        }
    }
    app.dirty = true;
}

/// Toggles boolean SSH fields or inserts a space in text fields.
pub fn modal_toggle(app: &mut CorvusApp) {
    let lang = app.language;
    let is_bool = matches!(
        app.modal.as_ref(),
        Some(ModalState::Ssh(state))
            if state.edit.as_ref().is_some_and(|edit| matches!(edit.focus, 10 | 11))
    );
    if is_bool {
        if let Some(ModalState::Ssh(inner)) = app.modal.as_mut()
            && let Some(edit) = inner.edit.as_mut()
        {
            let next = if ssh_field_value(edit, edit.focus) == "si" {
                "no"
            } else {
                "si"
            };
            let index = edit.focus;
            let _ = ssh_set_field(edit, index, next, lang);
            inner.error = None;
        }
    } else {
        super::edit_keys::modal_text(app, " ");
    }
    app.dirty = true;
}

/// Cycles focus with Tab inside SSH form, theme tokens or SSH profile list.
pub fn modal_tab(app: &mut CorvusApp, backwards: bool) {
    let profile_count = app.ssh.profiles.len();
    match app.modal.as_mut() {
        Some(ModalState::Ssh(state)) => {
            if let Some(edit) = state.edit.as_mut() {
                edit.focus = if backwards {
                    (edit.focus + 12) % 13
                } else {
                    (edit.focus + 1) % 13
                };
            } else if profile_count > 0 {
                let count = profile_count as i32;
                let current = state.selected.unwrap_or(0) as i32;
                let next = (current + if backwards { -1 } else { 1 }).rem_euclid(count);
                state.selected = Some(next as usize);
            }
        }
        Some(ModalState::Theme(state)) => {
            let count = crate::config::TOKEN_NAMES.len() + crate::app::modal::NUMERIC_COUNT;
            let next = match state.focus {
                None => {
                    if backwards {
                        count - 1
                    } else {
                        0
                    }
                }
                Some(index) if backwards => (index + count - 1) % count,
                Some(index) => (index + 1) % count,
            };
            state.focus = Some(next);
            state.numeric_focus = next.checked_sub(crate::config::TOKEN_NAMES.len());
            state.error = None;
        }
        _ => {}
    }
}
