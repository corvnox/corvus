// SPDX-License-Identifier: GPL-3.0-or-later

//! Click dispatch on modal controls.

use crate::ui::hit::ModalHit;

use super::super::super::modal::ModalState;
use super::super::super::state::CorvusApp;
use super::keys::submit_prompt;
use super::ssh_connect::{ssh_confirm_yes, ssh_connect_selected};
use super::ssh_ops::{
    ssh_delete_selected, ssh_duplicate_selected, ssh_edit_selected, ssh_start_edit,
};
use super::ssh_save::ssh_save_edit;
use super::theme_ops::theme_save;

/// Handles a click on a modal control.
pub fn handle_modal_hit(app: &mut CorvusApp, hit: ModalHit) {
    match hit {
        ModalHit::Close => app.modal = None,
        ModalHit::SshProfile(index) => {
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.selected = Some(index);
                state.edit = None;
                state.confirm = None;
                state.error = None;
            }
        }
        ModalHit::SshNew => ssh_start_edit(app, None),
        ModalHit::SshEdit => ssh_edit_selected(app),
        ModalHit::SshDuplicate => ssh_duplicate_selected(app),
        ModalHit::SshDelete => ssh_delete_selected(app),
        ModalHit::SshConnect => ssh_connect_selected(app),
        ModalHit::SshSave => ssh_save_edit(app),
        ModalHit::SshCancel => {
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.edit = None;
                state.confirm = None;
                state.error = None;
            }
        }
        ModalHit::SshField(index) => {
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut()
                && let Some(edit) = state.edit.as_mut()
            {
                edit.focus = index;
            }
        }
        ModalHit::SshConfirmYes => ssh_confirm_yes(app),
        ModalHit::SshConfirmNo => {
            if let Some(ModalState::Ssh(state)) = app.modal.as_mut() {
                state.confirm = None;
            }
        }
        ModalHit::ThemePreset(preset) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.working.preset = preset;
                state.working.clear_overrides();
                state.focus = None;
                state.error = None;
            }
        }
        ModalHit::ThemeToken(index) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.focus = Some(index);
                state.error = None;
            }
        }
        ModalHit::ThemeSave => theme_save(app),
        ModalHit::ThemeReset => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.working = crate::config::ThemeConfig::default();
                state.focus = None;
                state.error = None;
            }
        }
        ModalHit::ConfirmYes => {
            if let Some(ModalState::Confirm(state)) = app.modal.take() {
                app.confirm_action(state.action);
            }
        }
        ModalHit::ConfirmNo | ModalHit::PromptCancel => app.modal = None,
        ModalHit::PromptSubmit => submit_prompt(app),
    }
    app.dirty = true;
}
