// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal enter activation for prompts, confirms, theme and SSH forms.

use crate::app::modal::{ModalState, ssh_field_value, ssh_set_field};
use crate::app::state::CorvusApp;

use super::keys::submit_prompt;
use super::ssh_connect::{ssh_confirm_yes, ssh_connect_selected};
use super::ssh_save::ssh_save_edit;

/// Activates the focused modal action on Enter.
pub fn modal_enter(app: &mut CorvusApp) {
    match app.modal.clone() {
        Some(ModalState::Prompt(_)) => submit_prompt(app),
        Some(ModalState::Confirm(state)) => app.confirm_action(state.action),
        Some(ModalState::Theme(_)) => super::theme_ops::theme_save(app),
        Some(ModalState::Ssh(state)) => {
            if state.confirm.is_some() {
                ssh_confirm_yes(app);
            } else if state.edit.is_some() {
                if !toggle_bool_field(app) {
                    ssh_save_edit(app);
                }
            } else {
                ssh_connect_selected(app);
            }
        }
        None => {}
    }
    app.dirty = true;
}

fn toggle_bool_field(app: &mut CorvusApp) -> bool {
    let lang = app.language;
    let Some(ModalState::Ssh(inner)) = app.modal.as_mut() else {
        return false;
    };
    let Some(edit) = inner.edit.as_mut() else {
        return false;
    };
    if !matches!(edit.focus, 10 | 11) {
        return false;
    }
    let next = if ssh_field_value(edit, edit.focus) == "si" {
        "no"
    } else {
        "si"
    };
    let index = edit.focus;
    let _ = ssh_set_field(edit, index, next, lang);
    inner.error = None;
    true
}
