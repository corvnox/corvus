// SPDX-License-Identifier: GPL-3.0-or-later

//! PersistedState root document and format version.

use serde::{Deserialize, Serialize};

use super::tab::PersistedTab;

/// Current state format version.
pub const STATE_VERSION: u32 = 1;

/// Persisted Corvus state document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PersistedState {
    /// Format version.
    pub version: u32,
    /// Active tab id.
    pub active_tab: Option<u32>,
    /// Sidebar visibility.
    pub sidebar_visible: bool,
    /// Favorite folders (absolute paths, no secrets).
    pub favorites: Vec<String>,
    /// Recent folders (newest first).
    pub recent: Vec<String>,
    /// Tabs with layouts and pane specs.
    pub tabs: Vec<PersistedTab>,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            active_tab: None,
            sidebar_visible: true,
            favorites: Vec::new(),
            recent: Vec::new(),
            tabs: Vec::new(),
        }
    }
}
