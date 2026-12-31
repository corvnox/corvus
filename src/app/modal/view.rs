// SPDX-License-Identifier: GPL-3.0-or-later

//! Conversion from app modal state into localized UI paint views.

use super::edit::{ssh_field_labels, ssh_field_value};
use super::state::SshModalState;
use crate::i18n::Language;
use crate::ssh::SshCollection;
use crate::ui::model::{SshConfirmView, SshEditView, SshView};

/// Builds the SSH modal paint view from state and the loaded collection.
#[must_use]
pub fn ssh_view(state: &SshModalState, collection: &SshCollection, lang: Language) -> SshView {
    let edit = state.edit.as_ref().map(|edit| SshEditView {
        name: edit.name.clone(),
        fields: ssh_field_labels(lang)
            .into_iter()
            .enumerate()
            .map(|(index, label)| (label.to_owned(), ssh_field_value(edit, index)))
            .collect(),
        focus: edit.focus,
        is_new: edit.original.is_none(),
    });
    let confirm = state.confirm.as_ref().map(|confirm| SshConfirmView {
        name: confirm.name.clone(),
        destination: confirm.destination.clone(),
        preview: confirm.preview.clone(),
    });
    SshView {
        profiles: collection.profiles.clone(),
        selected: state.selected,
        edit,
        confirm,
        error: state.error.clone(),
        diagnostics: collection.diagnostics.clone(),
        helper: collection.helper.clone(),
    }
}
