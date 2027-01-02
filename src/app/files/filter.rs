// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel filter editing and row click activation.

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Appends filter text within bounds.
    pub fn files_push_filter(&mut self, text: &str) {
        let Some(panel) = self.files.as_mut() else {
            return;
        };
        if text.is_empty() || text.chars().any(char::is_control) {
            return;
        }
        if panel.filter.chars().count() + text.chars().count() > 64 {
            return;
        }
        panel.filter.push_str(text);
        panel.selected = 0;
        self.dirty = true;
    }

    /// Removes one filter character.
    pub fn files_backspace_filter(&mut self) {
        if let Some(panel) = self.files.as_mut() {
            panel.filter.pop();
            panel.selected = 0;
            self.dirty = true;
        }
    }

    /// Scrolls the preview line offset by signed `delta`.
    pub fn files_scroll(&mut self, delta: i32) {
        if let Some(panel) = self.files.as_mut() {
            let count = panel
                .preview
                .as_ref()
                .map(|preview| preview.lines.len())
                .unwrap_or(0);
            let next = (panel.scroll as i32 + delta).clamp(0, count as i32);
            panel.scroll = next as usize;
            self.dirty = true;
        }
    }

    /// Selects and activates a clicked tree row.
    pub fn files_click_row(&mut self, index: usize) {
        if let Some(panel) = self.files.as_mut() {
            panel.selected = index;
        }
        self.files_activate_selected();
    }
}
