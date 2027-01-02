// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings row activation and live step adjustments.

use crate::app::state::CorvusApp;

use super::adjust::adjust_row;
use super::model::SettingsTab;
use super::rows::SettingRow;

impl CorvusApp {
    /// Adjusts the selected general row by `delta` with live preview.
    pub fn settings_adjust_selected(&mut self, delta: i32) {
        let Some(state) = self.settings.as_ref() else {
            return;
        };
        if state.tab != SettingsTab::General {
            return;
        }
        let rows = self.settings_general_list();
        let Some(row) = rows
            .get(state.selected.min(rows.len().saturating_sub(1)))
            .copied()
        else {
            return;
        };
        let mut working = state.working.clone();
        match adjust_row(&mut working, row, delta) {
            Ok(()) => {
                if let Some(state) = self.settings.as_mut() {
                    state.working = working;
                    state.error = None;
                }
                self.apply_live_config();
            }
            Err(error) => self.set_settings_error(error),
        }
    }

    /// Activates the selected row (capture, inline edit, theme panel or step).
    pub fn settings_activate_selected(&mut self) {
        let Some(state) = self.settings.as_ref() else {
            return;
        };
        match state.tab {
            SettingsTab::Keys => {
                let list = self.settings_key_list();
                if let Some(index) = list.get(state.selected.min(list.len().saturating_sub(1))) {
                    let index = *index;
                    if let Some(state) = self.settings.as_mut() {
                        state.capture = Some(index);
                        state.editing = None;
                        state.error = None;
                    }
                    self.dirty = true;
                }
            }
            SettingsTab::General => {
                let rows = self.settings_general_list();
                let Some(row) = rows
                    .get(state.selected.min(rows.len().saturating_sub(1)))
                    .copied()
                else {
                    return;
                };
                match row {
                    SettingRow::FontFamily => {
                        let current = state.working.font.family.clone().unwrap_or_default();
                        if let Some(state) = self.settings.as_mut() {
                            state.editing = Some(current);
                            state.error = None;
                        }
                        self.dirty = true;
                    }
                    SettingRow::ThemeOpen => {
                        self.apply_live_config();
                        self.settings = None;
                        self.open_theme_modal();
                    }
                    _ => self.settings_adjust_selected(1),
                }
            }
        }
    }
}
