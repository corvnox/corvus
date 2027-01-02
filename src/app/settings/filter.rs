// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings filter field focus and query editing.

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Toggles keyboard focus on the filter field.
    pub fn settings_toggle_search(&mut self) {
        if let Some(state) = self.settings.as_mut() {
            state.search_focused = !state.search_focused;
        }
        self.dirty = true;
    }

    /// Appends filter text within bounds.
    pub fn settings_push_filter(&mut self, text: &str) {
        let Some(state) = self.settings.as_mut() else {
            return;
        };
        if text.is_empty()
            || text.chars().any(char::is_control)
            || state.filter.chars().count() + text.chars().count() > 64
        {
            return;
        }
        state.filter.push_str(text);
        state.selected = 0;
        self.dirty = true;
    }

    /// Removes one filter character.
    pub fn settings_backspace_filter(&mut self) {
        if let Some(state) = self.settings.as_mut() {
            state.filter.pop();
            state.selected = 0;
            self.dirty = true;
        }
    }
}
