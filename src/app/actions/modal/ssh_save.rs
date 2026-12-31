// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH profile form save handling.

use crate::app::modal::ModalState;
use crate::app::state::CorvusApp;
use crate::i18n::keys;

/// Validates and saves the SSH edit form, then refreshes the collection.
pub(in crate::app::actions) fn ssh_save_edit(app: &mut CorvusApp) {
    let Some(ModalState::Ssh(state)) = app.modal.as_mut() else {
        return;
    };
    let Some(edit) = state.edit.as_ref() else {
        return;
    };
    let name = edit.name.trim().to_owned();
    let original = edit.original.clone();
    let doc = edit.doc.clone();
    match app.ssh_store.save(&name, &doc) {
        Ok(()) => {
            if let Some(old) = &original
                && old != &name
            {
                let _ = app.ssh_store.delete(old);
            }
            app.refresh_ssh();
            let selected = app
                .ssh
                .profiles
                .iter()
                .position(|profile| profile.name == name);
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.edit = None;
                state.selected = selected;
                state.error = None;
            }
            app.notice = Some(app.trf(keys::notice::NOTICE_PROFILE_SAVED, &[("name", &name)]));
            app.dirty = true;
        }
        Err(error) => {
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.error = Some(error.to_string());
            }
        }
    }
}
