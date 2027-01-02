// SPDX-License-Identifier: GPL-3.0-or-later

//! Keymap chord capture, inline font family editing and per-action reset.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;
use crate::config::ShortcutsConfig;
use crate::config::shortcuts::{chord_from_key, validate_shortcuts_error};

use super::model::SettingsTab;
use super::shortcut_meta::filtered_keys;

impl CorvusApp {
    /// Resets the selected shortcut action to its default chord.
    pub fn settings_reset_selected_action(&mut self) {
        let Some(state) = self.settings.as_ref() else {
            return;
        };
        if state.tab != SettingsTab::Keys {
            return;
        }
        let list = filtered_keys(self.language, &state.filter, &state.working.shortcuts);
        let Some(index) = list
            .get(state.selected.min(list.len().saturating_sub(1)))
            .copied()
        else {
            return;
        };
        let default = ShortcutsConfig::default()
            .entry(index)
            .unwrap_or("")
            .to_owned();
        self.settings_set_shortcut(index, default);
    }

    fn settings_set_shortcut(&mut self, index: usize, value: String) {
        let Some(state) = self.settings.as_mut() else {
            return;
        };
        let previous = state
            .working
            .shortcuts
            .entry(index)
            .unwrap_or("")
            .to_owned();
        if !state.working.shortcuts.set_entry(index, value) {
            return;
        }
        state.capture = None;
        match validate_shortcuts_error(&state.working.shortcuts) {
            Ok(()) => {
                state.error = None;
                self.apply_live_config();
            }
            Err(error) => {
                state.working.shortcuts.set_entry(index, previous);
                self.set_settings_error(error);
            }
        }
        self.dirty = true;
    }

    /// Handles a key while chord capture is active; returns `false` if inactive.
    pub fn settings_capture_input(
        &mut self,
        logical: &Key,
        mods: ModifiersState,
        escape: bool,
    ) -> bool {
        let Some(state) = self.settings.as_ref() else {
            return false;
        };
        let Some(index) = state.capture else {
            return false;
        };
        if escape {
            if let Some(state) = self.settings.as_mut() {
                state.capture = None;
            }
            self.dirty = true;
            return true;
        }
        if matches!(logical, Key::Named(NamedKey::Backspace)) {
            self.settings_set_shortcut(index, String::new());
            return true;
        }
        if let Some(chord) = chord_from_key(logical, mods) {
            self.settings_set_shortcut(index, chord);
        }
        true
    }
}
