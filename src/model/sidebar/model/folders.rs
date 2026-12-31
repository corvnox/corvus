// SPDX-License-Identifier: GPL-3.0-or-later

//! Favorites and recent folder list management with path validation.

use std::path::{Path, PathBuf};

use super::state::{MAX_FOLDER_ENTRIES, MAX_PATH_BYTES, SidebarModel};

impl SidebarModel {
    /// Adds an absolute, bounded folder path to favorites (deduplicated).
    pub fn add_favorite(&mut self, path: &Path) -> bool {
        let Some(path) = valid_folder(path) else {
            return false;
        };
        if self.favorites.iter().any(|existing| existing == &path) {
            return false;
        }
        if self.favorites.len() >= MAX_FOLDER_ENTRIES {
            self.favorites.remove(0);
        }
        self.favorites.push(path);
        true
    }

    /// Removes a favorite by index.
    pub fn remove_favorite(&mut self, index: usize) -> bool {
        if index < self.favorites.len() {
            self.favorites.remove(index);
            true
        } else {
            false
        }
    }

    /// Records a folder as most recent (deduplicated, newest first).
    pub fn add_recent(&mut self, path: &Path) {
        let Some(path) = valid_folder(path) else {
            return;
        };
        self.recent.retain(|existing| existing != &path);
        self.recent.insert(0, path);
        self.recent.truncate(MAX_FOLDER_ENTRIES);
    }

    /// Removes a recent entry by index.
    pub fn remove_recent(&mut self, index: usize) -> bool {
        if index < self.recent.len() {
            self.recent.remove(index);
            true
        } else {
            false
        }
    }
}

fn valid_folder(path: &Path) -> Option<PathBuf> {
    let raw = path.to_str()?;
    if raw.is_empty() || raw.len() > MAX_PATH_BYTES || raw.chars().any(char::is_control) {
        return None;
    }
    path.is_absolute().then(|| path.to_path_buf())
}
