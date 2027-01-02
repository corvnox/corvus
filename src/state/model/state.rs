// SPDX-License-Identifier: GPL-3.0-or-later

//! PersistedState root document and format version.

use serde::{Deserialize, Serialize};

use super::layout::PersistedLayout;
use super::tab::PersistedTab;
use super::workspace::PersistedWorkspace;

/// Current state format version.
pub const STATE_VERSION: u32 = 2;

/// Persisted Corvus state document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PersistedState {
    /// Format version.
    pub version: u32,
    /// Active workspace id.
    pub active_workspace: Option<u32>,
    /// Legacy version 1 active tab id, read for migration only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_tab: Option<u32>,
    /// Sidebar visibility.
    pub sidebar_visible: bool,
    /// Persisted logical window width.
    #[serde(default)]
    pub window_width: Option<u32>,
    /// Persisted logical window height.
    #[serde(default)]
    pub window_height: Option<u32>,
    /// Persisted sidebar width in logical pixels.
    #[serde(default)]
    pub sidebar_width: Option<u32>,
    /// Persisted collapsed workspace ids.
    #[serde(default)]
    pub collapsed_workspaces: Vec<u32>,
    /// Favorite folders (absolute paths, no secrets).
    pub favorites: Vec<String>,
    /// Recent folders (newest first).
    pub recent: Vec<String>,
    /// Workspaces with nested terminal tabs and layouts.
    pub workspaces: Vec<PersistedWorkspace>,
    /// Legacy version 1 flat tabs, read for migration only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<PersistedTab>,
    /// Saved workspace layouts (bounded, validated).
    #[serde(default)]
    pub layouts: Vec<PersistedLayout>,
    /// Recent palette action identifiers (bounded, no secrets).
    #[serde(default)]
    pub recent_actions: Vec<String>,
    /// Persisted logical window x position (validated range).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_x: Option<i32>,
    /// Persisted logical window y position (validated range).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_y: Option<i32>,
    /// Optional default layout reference ("workspace:name").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_layout: Option<String>,
    /// Whether the UI 3 welcome/onboarding overlay was already shown.
    #[serde(default)]
    pub welcome_seen: bool,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            active_workspace: None,
            active_tab: None,
            sidebar_visible: true,
            window_width: None,
            window_height: None,
            sidebar_width: None,
            collapsed_workspaces: Vec::new(),
            favorites: Vec::new(),
            recent: Vec::new(),
            workspaces: Vec::new(),
            tabs: Vec::new(),
            layouts: Vec::new(),
            recent_actions: Vec::new(),
            window_x: None,
            window_y: None,
            default_layout: None,
            welcome_seen: false,
        }
    }
}
