// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual color picker hit for the focused theme token/ANSI field.

use crate::app::modal::{ANSI_START, OPTION_START, TOKEN_COUNT, color_choices, cycle_option};
use crate::app::{CorvusApp, modal::ModalState};

pub(super) fn color_pick(app: &mut CorvusApp, choice: usize) {
    let hex = color_choices().get(choice).cloned();
    if let (Some(hex), Some(ModalState::Theme(state))) = (hex, app.modal.as_mut())
        && let Some(focus) = state.focus
    {
        let result = if focus < TOKEN_COUNT {
            crate::app::modal::theme_set_token(&mut state.working, focus, &hex)
        } else if (ANSI_START..OPTION_START).contains(&focus) {
            state.working.set_ansi(focus - ANSI_START, &hex)
        } else {
            Ok(())
        };
        match result {
            Ok(()) => state.error = None,
            Err(error) => state.error = Some(error),
        }
    }
    app.dirty = true;
}

pub(super) fn ansi_hit(app: &mut CorvusApp, index: usize) {
    if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
        state.focus = Some(ANSI_START + index);
        state.numeric_focus = None;
        state.error = None;
    }
    app.dirty = true;
}

pub(super) fn option_hit(app: &mut CorvusApp, index: usize) {
    if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
        cycle_option(&mut state.working, index);
        state.focus = Some(OPTION_START + index);
        state.numeric_focus = None;
        state.error = None;
    }
    app.dirty = true;
}
