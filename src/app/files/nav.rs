// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel row navigation, activation and expansion.

use crate::app::state::CorvusApp;

use super::model::FilesMode;

impl CorvusApp {
    /// Moves the row selection by `delta`.
    pub fn files_move(&mut self, delta: i32) {
        let Some(panel) = self.files.as_ref() else {
            return;
        };
        let count = panel.tree.rows(&panel.filter).len();
        if count == 0 {
            return;
        }
        let index = panel.selected.min(count - 1) as i32 + delta;
        let clamped = index.clamp(0, count as i32 - 1) as usize;
        if let Some(panel) = self.files.as_mut() {
            panel.selected = clamped;
        }
        self.dirty = true;
    }

    /// Activates the selected row (toggle dir, preview file or pick).
    pub fn files_activate_selected(&mut self) {
        let Some(entry) = self.files_selected_entry() else {
            return;
        };
        let mode = self.files.as_ref().map(|panel| panel.mode);
        if entry.is_dir {
            if mode == Some(FilesMode::PickFolder) {
                self.open_folder_tab(entry.path);
                self.files = None;
                self.dirty = true;
                return;
            }
            if let Some(panel) = self.files.as_mut() {
                let _ = panel.tree.toggle(&entry.path);
            }
        } else if mode == Some(FilesMode::PickFile) {
            self.open_file_preview(entry.path);
        } else {
            self.files_load_preview(&entry.path);
        }
        self.dirty = true;
    }

    /// Expands the selected directory row.
    pub fn files_expand_selected(&mut self) {
        if let Some(entry) = self.files_selected_entry()
            && entry.is_dir
            && let Some(panel) = self.files.as_mut()
        {
            let _ = panel.tree.expand(&entry.path);
            self.dirty = true;
        }
    }

    /// Collapses the selected directory row.
    pub fn files_collapse_selected(&mut self) {
        if let Some(entry) = self.files_selected_entry()
            && entry.is_dir
            && let Some(panel) = self.files.as_mut()
        {
            panel.tree.collapse(&entry.path);
            self.dirty = true;
        }
    }
}
