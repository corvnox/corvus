// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel click dispatch: presets, groups, numerics, files and save.

use crate::app::modal::ModalState;
use crate::app::modal::{NUMERIC_COUNT, step_numeric};
use crate::app::state::CorvusApp;
use crate::config::TOKEN_NAMES;
use crate::ui::hit::ModalHit;

use super::theme_files::{theme_export, theme_import};
use super::theme_ops::theme_save;

/// Handles theme-panel hits; returns true when handled.
pub(super) fn theme_hit(app: &mut CorvusApp, hit: &ModalHit) -> bool {
    match hit {
        ModalHit::ThemePreset(preset) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.working.mode = None;
                state.working.preset = *preset;
                state.working.clear_overrides();
                state.focus = None;
                state.numeric_focus = None;
                state.error = None;
                state.scroll = 0;
            }
        }
        ModalHit::ThemeToken(index) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.focus = Some(*index);
                state.numeric_focus = None;
                state.error = None;
            }
        }
        ModalHit::ThemeGroup(index) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut()
                && let Some(slot) = state.collapsed.get_mut(*index)
            {
                *slot = !*slot;
            }
        }
        ModalHit::ThemeNumeric(index) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut()
                && *index < NUMERIC_COUNT
            {
                state.focus = Some(TOKEN_NAMES.len() + *index);
                state.numeric_focus = Some(*index);
                state.error = None;
            }
        }
        ModalHit::ThemeAnsi(index) => super::theme_pick::ansi_hit(app, *index),
        ModalHit::ThemeOption(index) => super::theme_pick::option_hit(app, *index),
        ModalHit::ThemeColorPick(choice) => super::theme_pick::color_pick(app, *choice),
        ModalHit::ThemeNumericDec(index) | ModalHit::ThemeNumericInc(index) => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut()
                && *index < NUMERIC_COUNT
            {
                let dir = if matches!(hit, ModalHit::ThemeNumericInc(_)) {
                    1
                } else {
                    -1
                };
                step_numeric(&mut state.working, *index, dir);
                state.focus = Some(TOKEN_NAMES.len() + *index);
                state.numeric_focus = Some(*index);
                state.error = None;
            }
        }
        ModalHit::ThemeImport => theme_import(app),
        ModalHit::ThemeExport => theme_export(app),
        ModalHit::ThemeRevert => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.working = state.original.clone();
                state.focus = None;
                state.numeric_focus = None;
                state.error = None;
                state.scroll = 0;
            }
        }
        ModalHit::ThemeSave => theme_save(app),
        ModalHit::ThemeReset => {
            if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
                state.working = crate::config::ThemeConfig::default();
                state.focus = None;
                state.numeric_focus = None;
                state.error = None;
                state.scroll = 0;
            }
        }
        _ => return false,
    }
    true
}
