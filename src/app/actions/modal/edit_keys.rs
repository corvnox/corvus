// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal text and backspace editing for prompt, SSH and theme fields.

use crate::app::modal::{
    ModalState, ssh_field_value, ssh_set_field, theme_set_token, theme_token_value,
};
use crate::app::state::CorvusApp;

/// Applies a modal keyboard text edit (character input).
pub fn modal_text(app: &mut CorvusApp, text: &str) {
    if text.is_empty() {
        return;
    }
    match app.modal.as_mut() {
        Some(ModalState::Prompt(state)) => {
            if state.value.chars().count() < 64 && !text.chars().any(char::is_control) {
                state.value.push_str(text);
            }
        }
        Some(ModalState::Ssh(state)) => {
            let Some(edit) = state.edit.as_mut() else {
                return;
            };
            let index = edit.focus;
            if matches!(index, 10 | 11) {
                return;
            }
            let mut value = ssh_field_value(edit, index);
            value.push_str(text);
            match ssh_set_field(edit, index, &value) {
                Ok(()) => state.error = None,
                Err(error) => state.error = Some(error),
            }
        }
        Some(ModalState::Theme(state)) => {
            if let Some(index) = state.focus {
                let mut value = theme_token_value(&state.working, index);
                value.push_str(text);
                match theme_set_token(&mut state.working, index, &value) {
                    Ok(()) => state.error = None,
                    Err(error) => state.error = Some(error),
                }
            }
        }
        _ => {}
    }
}

/// Applies a modal backspace edit.
pub fn modal_backspace(app: &mut CorvusApp) {
    match app.modal.as_mut() {
        Some(ModalState::Prompt(state)) => {
            state.value.pop();
        }
        Some(ModalState::Ssh(state)) => {
            let Some(edit) = state.edit.as_mut() else {
                return;
            };
            let index = edit.focus;
            if matches!(index, 10 | 11) {
                return;
            }
            let mut value = ssh_field_value(edit, index);
            value.pop();
            match ssh_set_field(edit, index, &value) {
                Ok(()) => state.error = None,
                Err(error) => state.error = Some(error),
            }
        }
        Some(ModalState::Theme(state)) => {
            if let Some(index) = state.focus {
                let mut value = theme_token_value(&state.working, index);
                value.pop();
                match theme_set_token(&mut state.working, index, &value) {
                    Ok(()) => state.error = None,
                    Err(error) => state.error = Some(error),
                }
            }
        }
        _ => {}
    }
}
