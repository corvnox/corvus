// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH connect preview, confirmation and confirmed connect action.

use crate::app::modal::{ModalState, SshConfirmState};
use crate::app::state::CorvusApp;
use crate::ssh::preview_line;

use super::ssh_ops::selected_profile;

/// Starts strict connect preview and confirmation for the selected profile.
pub(in crate::app::actions) fn ssh_connect_selected(app: &mut CorvusApp) {
    let Some(name) = selected_profile(app) else {
        return;
    };
    match app.ssh_store.connect_preview(&name) {
        Ok(preview) => {
            let destination = app
                .ssh
                .find(&name)
                .map(|view| view.destination())
                .unwrap_or_default();
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.confirm = Some(SshConfirmState {
                    name,
                    destination,
                    preview: preview_line(&preview),
                });
                state.edit = None;
                state.error = None;
            }
        }
        Err(error) => {
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.error = Some(error.to_string());
            }
        }
    }
}

/// Confirms SSH connection and opens a tab.
pub(in crate::app::actions) fn ssh_confirm_yes(app: &mut CorvusApp) {
    let Some(ModalState::Ssh(state)) = app.modal.as_ref() else {
        return;
    };
    let Some(confirm) = &state.confirm else {
        return;
    };
    let name = confirm.name.clone();
    app.modal = None;
    app.open_ssh_tab(&name);
}
