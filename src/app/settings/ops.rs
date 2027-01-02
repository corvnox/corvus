// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening, saving, reverting and resetting the settings overlay.

use crate::app::state::CorvusApp;
use crate::i18n::keys;

use super::model::{SettingsState, SettingsTab};

impl CorvusApp {
    /// Opens the general settings panel.
    pub fn open_settings(&mut self) {
        self.open_settings_tab(SettingsTab::General);
    }

    /// Opens the keymap editor tab.
    pub fn open_keymap(&mut self) {
        self.open_settings_tab(SettingsTab::Keys);
    }

    fn open_settings_tab(&mut self, tab: SettingsTab) {
        self.context = None;
        self.modal = None;
        self.palette = None;
        self.files = None;
        self.welcome = None;
        self.layouts_panel = None;
        self.detached = None;
        self.settings = Some(SettingsState {
            tab,
            working: self.config.clone(),
            original: self.config.clone(),
            selected: 0,
            scroll: 0,
            filter: String::new(),
            search_focused: false,
            capture: None,
            editing: None,
            error: None,
        });
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Validates and writes the working config atomically (`0600`).
    pub fn settings_save(&mut self) {
        let Some(working) = self.settings.as_ref().map(|state| state.working.clone()) else {
            return;
        };
        if let Err(error) = working.validate() {
            self.set_settings_error(error.to_string());
            return;
        }
        match crate::config::save_atomic(&self.config_path, &working) {
            Ok(()) => {
                if let Some(state) = self.settings.as_mut() {
                    state.original = working.clone();
                    state.error = None;
                }
                self.apply_config_value(working);
                self.notice = Some(self.tr(keys::settings::SETTINGS_SAVED).to_owned());
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::settings::SETTINGS_SAVE_FAILED,
                    &[("error", &error.to_string())],
                ));
            }
        }
        self.dirty = true;
    }

    pub(super) fn set_settings_error(&mut self, message: String) {
        let lang = self.language;
        let text = crate::i18n::format(
            lang,
            keys::settings::SETTINGS_INVALID,
            &[("error", &message)],
        );
        if let Some(state) = self.settings.as_mut() {
            state.error = Some(text);
        }
        self.dirty = true;
    }
}
