// SPDX-License-Identifier: GPL-3.0-or-later

//! Revert, reset and close lifecycle for the settings overlay.

use crate::app::state::CorvusApp;
use crate::config::CorvusConfig;

impl CorvusApp {
    /// Reverts working changes back to the original saved config.
    pub fn settings_revert(&mut self) {
        if let Some(state) = self.settings.as_mut() {
            state.working = state.original.clone();
            state.error = None;
            state.capture = None;
            state.editing = None;
        }
        self.apply_live_config();
    }

    /// Resets working config to defaults (preserving local profiles).
    pub fn settings_reset(&mut self) {
        if let Some(state) = self.settings.as_mut() {
            let profiles = state.original.profiles.clone();
            state.working = CorvusConfig {
                profiles,
                ..CorvusConfig::default()
            };
            state.error = None;
            state.capture = None;
            state.editing = None;
            state.selected = 0;
            state.scroll = 0;
        }
        self.apply_live_config();
    }

    /// Closes the settings overlay, reverting unsaved live changes.
    pub fn settings_close(&mut self) {
        let Some(state) = self.settings.take() else {
            return;
        };
        self.apply_config_value(state.original);
        self.dirty = true;
    }
}
