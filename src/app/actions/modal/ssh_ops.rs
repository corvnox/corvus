// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH modal operations: create/edit/duplicate/delete and selection lookup.

use crate::app::modal::{ConfirmAction, ModalState, confirm_modal, edit_ssh, new_ssh_edit};
use crate::app::state::CorvusApp;
use crate::i18n::keys;

/// Starts the SSH edit form for a new or existing profile.
pub(in crate::app::actions) fn ssh_start_edit(app: &mut CorvusApp, name: Option<&str>) {
    if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
        state.edit = Some(match name {
            None => new_ssh_edit(),
            Some(name) => match app.ssh_store.document(name) {
                Ok(doc) => edit_ssh(name, doc),
                Err(error) => {
                    state.error = Some(error.to_string());
                    return;
                }
            },
        });
        state.confirm = None;
        state.error = None;
    }
}

/// Opens the edit form for the selected profile.
pub(in crate::app::actions) fn ssh_edit_selected(app: &mut CorvusApp) {
    let Some(name) = selected_profile(app) else {
        return;
    };
    ssh_start_edit(app, Some(&name));
}

/// Duplicates the selected profile.
pub(in crate::app::actions) fn ssh_duplicate_selected(app: &mut CorvusApp) {
    let Some(name) = selected_profile(app) else {
        return;
    };
    app.duplicate_ssh(&name);
}

/// Confirms deletion of the selected profile.
pub(in crate::app::actions) fn ssh_delete_selected(app: &mut CorvusApp) {
    let Some(name) = selected_profile(app) else {
        return;
    };
    let body = app.trf(keys::modal::MODAL_DELETE_SSH_BODY, &[("name", &name)]);
    app.modal = Some(confirm_modal(
        app.language,
        app.tr(keys::modal::MODAL_DELETE_SSH_TITLE),
        &body,
        None,
        ConfirmAction::DeleteSsh(name),
    ));
}

/// Returns the selected SSH profile name.
pub(in crate::app::actions) fn selected_profile(app: &CorvusApp) -> Option<String> {
    let Some(ModalState::Ssh(state)) = app.modal.as_ref() else {
        return None;
    };
    let index = state.selected?;
    app.ssh.profiles.get(index).map(|view| view.name.clone())
}
