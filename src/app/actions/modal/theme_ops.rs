// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel save handling.

use crate::app::modal::ModalState;
use crate::app::state::CorvusApp;
use crate::i18n::keys;

/// Validates, writes config and applies the working theme.
pub(super) fn theme_save(app: &mut CorvusApp) {
    let Some(ModalState::Theme(state)) = app.modal.as_ref() else {
        return;
    };
    let mut config = app.config.clone();
    config.theme = state.working.clone();
    if let Err(error) = config.validate() {
        if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
            state.error = Some(error.to_string());
        }
        return;
    }
    match crate::config::save_atomic(&app.config_path, &config) {
        Ok(()) => {
            app.config = config;
            app.apply_theme();
            app.modal = None;
            app.notice = Some(app.tr(keys::layout::THEME_SAVED).to_owned());
        }
        Err(error) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.error = Some(error.to_string());
            }
        }
    }
}
