// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar state container, collapse toggles and filter query editing.

use std::path::PathBuf;

use crate::model::sidebar::filter::sanitize_query;
use crate::model::sidebar::section::SidebarSection;

/// Maximum stored favorites/recent paths.
pub const MAX_FOLDER_ENTRIES: usize = 32;
/// Maximum stored path bytes.
pub const MAX_PATH_BYTES: usize = 4096;

/// Mutable sidebar state independent of rendering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarModel {
    /// Favorite folder paths.
    pub favorites: Vec<PathBuf>,
    /// Most recently opened folder paths (newest first).
    pub recent: Vec<PathBuf>,
    /// Collapsed flags indexed by [`SidebarSection::index`].
    pub collapsed: [bool; 5],
    /// Current filter query.
    pub query: String,
    /// Whether sidebar is visible.
    pub visible: bool,
    /// Whether the SSH section/button should be shown.
    pub ssh_available: bool,
    /// Resolved SSH helper name for status display.
    pub ssh_helper: Option<String>,
}

impl Default for SidebarModel {
    fn default() -> Self {
        Self {
            favorites: Vec::new(),
            recent: Vec::new(),
            collapsed: [false; 5],
            query: String::new(),
            visible: true,
            ssh_available: false,
            ssh_helper: None,
        }
    }
}

impl SidebarModel {
    /// Toggles collapse state for a section.
    pub fn toggle_section(&mut self, section: SidebarSection) {
        let slot = &mut self.collapsed[section.index()];
        *slot = !*slot;
    }

    /// Whether a section is expanded.
    #[must_use]
    pub const fn is_expanded(&self, section: SidebarSection) -> bool {
        !self.collapsed[section.index()]
    }

    /// Replaces the filter query with sanitized bounded text.
    pub fn set_query(&mut self, query: &str) {
        self.query = sanitize_query(query);
    }

    /// Appends a character to the filter query while bounded.
    pub fn push_query_char(&mut self, ch: char) {
        if !ch.is_control() && self.query.chars().count() < 48 {
            self.query.push(ch);
        }
    }

    /// Removes the last filter character.
    pub fn pop_query_char(&mut self) {
        self.query.pop();
    }
}
