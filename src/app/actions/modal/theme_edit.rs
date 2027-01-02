// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel token, numeric and ANSI text editing.

use crate::app::modal::{
    ANSI_START, ModalState, NUMERIC_COUNT, NUMERIC_START, OPTION_START, TOKEN_COUNT, numeric_value,
    set_numeric, theme_set_token, theme_token_value,
};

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
    if index < TOKEN_COUNT {
        let mut value = theme_token_value(&state.working, index);
        value.push_str(text);
        match theme_set_token(&mut state.working, index, &value) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    } else if (ANSI_START..OPTION_START).contains(&index) {
        let ansi_index = index - ANSI_START;
        let mut value = state.working.ansi_value(ansi_index);
        value.push_str(text);
        match state.working.set_ansi(ansi_index, &value) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    } else if (NUMERIC_START..ANSI_START).contains(&index) {
        let numeric_index = index - NUMERIC_START;
        if numeric_index >= NUMERIC_COUNT {
            return;
        }
        let mut value = numeric_value(&state.working, numeric_index);
        value.push_str(text);
        match set_numeric(&mut state.working, numeric_index, &value, lang) {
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
    if index < TOKEN_COUNT {
        let mut value = theme_token_value(&state.working, index);
        value.pop();
        match theme_set_token(&mut state.working, index, &value) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    } else if (ANSI_START..OPTION_START).contains(&index) {
        let ansi_index = index - ANSI_START;
        let mut value = state.working.ansi_value(ansi_index);
        value.pop();
        match state.working.set_ansi(ansi_index, &value) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    } else if (NUMERIC_START..ANSI_START).contains(&index) {
        let numeric_index = index - NUMERIC_START;
        if numeric_index >= NUMERIC_COUNT {
            return;
        }
        let mut value = numeric_value(&state.working, numeric_index);
        value.pop();
        if value.is_empty() {
            state.error = Some(
                crate::i18n::text(lang, crate::i18n::keys::messages::ERROR_VALUE_REQUIRED)
                    .to_owned(),
            );
            return;
        }
        match set_numeric(&mut state.working, numeric_index, &value, lang) {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    }
}
