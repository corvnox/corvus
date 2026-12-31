// SPDX-License-Identifier: GPL-3.0-or-later

//! Conversion from app modal state into UI paint views.

use crate::ssh::SshCollection;
use crate::theme::ThemePreset;
use crate::ui::model::{SshConfirmView, SshEditView, SshView, ThemeView};

use super::edit::{ssh_field_labels, ssh_field_value, theme_token_labels, theme_token_value};
use super::state::{SshModalState, ThemeModalState};

/// Builds the SSH modal paint view from state and the loaded collection.
#[must_use]
pub fn ssh_view(state: &SshModalState, collection: &SshCollection) -> SshView {
    let edit = state.edit.as_ref().map(|edit| SshEditView {
        name: edit.name.clone(),
        fields: ssh_field_labels()
            .iter()
            .enumerate()
            .map(|(index, label)| ((*label).to_owned(), ssh_field_value(edit, index)))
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

/// Builds the theme panel paint view with live resolved token values.
#[must_use]
pub fn theme_view(state: &ThemeModalState) -> ThemeView {
    let presets = ThemePreset::ALL
        .iter()
        .map(|preset| (*preset, *preset == state.working.preset))
        .collect();
    let tokens = theme_token_labels()
        .iter()
        .enumerate()
        .map(|(index, label)| {
            (
                (*label).to_owned(),
                theme_token_value(&state.working, index),
            )
        })
        .collect();
    ThemeView {
        presets,
        selected: state.working.preset,
        tokens,
        focus: state.focus,
        error: state.error.clone(),
    }
}
