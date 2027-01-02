// SPDX-License-Identifier: GPL-3.0-or-later

//! Configurable keyboard shortcut chord strings.

use serde::{Deserialize, Serialize};

/// Configurable shortcut chords (empty string disables a binding).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ShortcutsConfig {
    pub new_workspace: String,
    pub close_workspace: String,
    pub next_workspace: String,
    pub prev_workspace: String,
    pub new_tab: String,
    pub close_tab: String,
    pub next_tab: String,
    pub prev_tab: String,
    pub split_right: String,
    pub split_down: String,
    pub close_pane: String,
    pub next_pane: String,
    pub prev_pane: String,
    pub toggle_sidebar: String,
    pub themes: String,
    pub palette: String,
    pub zoom: String,
    pub paste_clipboard: String,
    pub copy_selection: String,
    pub copy_mode: String,
    pub search: String,
    pub quick_open: String,
    pub files: String,
    pub launcher: String,
    pub settings: String,
    pub keymap: String,
    pub welcome: String,
    pub fullscreen: String,
    pub zen: String,
    pub quit: String,
}
