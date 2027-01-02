// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening, navigating and activating welcome quick actions.

use crate::app::state::CorvusApp;

use super::entries::entries;
use super::model::WelcomeState;

impl CorvusApp {
    /// Opens the welcome/first-run overlay.
    pub fn open_welcome(&mut self) {
        self.palette = None;
        self.context = None;
        self.files = None;
        self.settings = None;
        self.layouts_panel = None;
        self.detached = None;
        self.modal = None;
        self.welcome = Some(WelcomeState::default());
        self.welcome_seen = true;
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Closes the welcome overlay.
    pub fn close_welcome(&mut self) {
        self.welcome = None;
        self.persist();
        self.dirty = true;
    }

    /// Moves the selected welcome row by `delta`.
    pub fn welcome_move(&mut self, delta: i32) {
        let count = entries(self).len();
        if count == 0 {
            return;
        }
        let current = self
            .welcome
            .as_ref()
            .map(|state| state.selected.min(count - 1) as i32)
            .unwrap_or(0);
        let next = (current + delta).clamp(0, count as i32 - 1) as usize;
        if let Some(state) = self.welcome.as_mut() {
            state.selected = next;
        }
        self.dirty = true;
    }

    /// Executes the selected welcome action or recent folder.
    pub fn welcome_activate_selected(&mut self) {
        let items = entries(self);
        let Some(state) = self.welcome.as_ref() else {
            return;
        };
        let index = state.selected.min(items.len().saturating_sub(1));
        let Some(entry) = items.get(index).cloned() else {
            return;
        };
        self.welcome = None;
        self.persist();
        self.execute_palette_action(entry.action);
        self.dirty = true;
    }

    /// Selects and activates a clicked welcome row.
    pub fn welcome_click(&mut self, index: usize) {
        if let Some(state) = self.welcome.as_mut() {
            state.selected = index;
        }
        self.welcome_activate_selected();
    }
}
