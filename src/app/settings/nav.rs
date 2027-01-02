// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings navigation, live adjustment, activation and filter editing.

use crate::app::state::CorvusApp;

use super::model::SettingsTab;
use super::rows::SettingRow;
use super::sections::filtered_general;
use super::shortcut_meta::filtered_keys;

impl CorvusApp {
    pub(super) fn settings_general_list(&self) -> Vec<SettingRow> {
        self.settings.as_ref().map_or_else(Vec::new, |state| {
            filtered_general(self.language, &state.filter)
        })
    }

    pub(super) fn settings_key_list(&self) -> Vec<usize> {
        self.settings.as_ref().map_or_else(Vec::new, |state| {
            filtered_keys(self.language, &state.filter, &state.working.shortcuts)
        })
    }

    fn settings_len(&self) -> usize {
        match self.settings.as_ref().map(|state| state.tab) {
            Some(SettingsTab::General) => self.settings_general_list().len(),
            Some(SettingsTab::Keys) => self.settings_key_list().len(),
            None => 0,
        }
    }

    /// Moves the selected row by `delta`.
    pub fn settings_move(&mut self, delta: i32) {
        let len = self.settings_len();
        if len == 0 {
            return;
        }
        let current = self
            .settings
            .as_ref()
            .map(|state| state.selected.min(len - 1) as i32)
            .unwrap_or(0);
        let next = (current + delta).clamp(0, len as i32 - 1) as usize;
        if let Some(state) = self.settings.as_mut() {
            state.selected = next;
        }
        self.dirty = true;
    }

    /// Scrolls the settings list by wheel delta (moves selection).
    pub fn settings_scroll(&mut self, lines: i32) {
        self.settings_move(lines);
    }

    /// Switches between the general and keymap tabs.
    pub fn settings_toggle_tab(&mut self) {
        if let Some(state) = self.settings.as_mut() {
            state.tab = match state.tab {
                SettingsTab::General => SettingsTab::Keys,
                SettingsTab::Keys => SettingsTab::General,
            };
            state.selected = 0;
            state.scroll = 0;
            state.capture = None;
            state.editing = None;
            state.error = None;
        }
        self.dirty = true;
    }
}
