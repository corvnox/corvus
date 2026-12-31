// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel token and numeric text editing.

use crate::app::modal::{ModalState, theme_set_token, theme_token_value};
use crate::app::modal::{NUMERIC_COUNT, numeric_value, set_numeric};
use crate::config::TOKEN_NAMES;

pub(super) fn theme_text(app: &mut crate::app::state::CorvusApp, text: &str) {
    let lang = app.language;
    let Some(ModalState::Theme(state)) = app.modal.as_mut() else {
        return;
    };
    let Some(index) = state.focus else {
        return;
    };
    if text.chars().any(char::is_control) {
        return;
    }
    if index < TOKEN_NAMES.len() {
        let mut value = theme_token_value(&state.working, index);
        value.push_str(text);
        match theme_set_token(&mut state.working, index, &value) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    } else {
        let nf = index - TOKEN_NAMES.len();
        if nf >= NUMERIC_COUNT {
            return;
        }
        let mut value = numeric_value(&state.working, nf);
        value.push_str(text);
        match set_numeric(&mut state.working, nf, &value, lang) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    }
}

pub(super) fn theme_backspace(app: &mut crate::app::state::CorvusApp) {
    let lang = app.language;
    let Some(ModalState::Theme(state)) = app.modal.as_mut() else {
        return;
    };
    let Some(index) = state.focus else {
        return;
    };
    if index < TOKEN_NAMES.len() {
        let mut value = theme_token_value(&state.working, index);
        value.pop();
        match theme_set_token(&mut state.working, index, &value) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    } else {
        let nf = index - TOKEN_NAMES.len();
        if nf >= NUMERIC_COUNT {
            return;
        }
        let mut value = numeric_value(&state.working, nf);
        value.pop();
        if value.is_empty() {
            state.error = Some(
                crate::i18n::text(lang, crate::i18n::keys::messages::ERROR_VALUE_REQUIRED)
                    .to_owned(),
            );
            return;
        }
        match set_numeric(&mut state.working, nf, &value, lang) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    }
}
