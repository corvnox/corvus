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
    pub quit: String,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        Self {
            new_workspace: String::from("Ctrl+Shift+N"),
            close_workspace: String::new(),
            next_workspace: String::from("Ctrl+Alt+Tab"),
            prev_workspace: String::from("Ctrl+Alt+Shift+Tab"),
            new_tab: String::from("Ctrl+Shift+T"),
            close_tab: String::from("Ctrl+Shift+W"),
            next_tab: String::from("Ctrl+Tab"),
            prev_tab: String::from("Ctrl+Shift+Tab"),
            split_right: String::from("Ctrl+Shift+D"),
            split_down: String::from("Ctrl+Shift+E"),
            close_pane: String::from("Ctrl+Shift+X"),
            next_pane: String::from("Ctrl+Shift+]"),
            prev_pane: String::from("Ctrl+Shift+["),
            toggle_sidebar: String::from("Ctrl+Shift+B"),
            themes: String::from("Ctrl+Shift+R"),
            palette: String::from("Ctrl+Shift+P"),
            zoom: String::from("F6"),
            paste_clipboard: String::from("Ctrl+Shift+V"),
            quit: String::from("Ctrl+Shift+Q"),
        }
    }
}

impl ShortcutsConfig {
    /// All configured bindings as (field name, chord string).
    #[must_use]
    pub fn entries(&self) -> [(&'static str, &str); 19] {
        [
            ("new_workspace", &self.new_workspace),
            ("close_workspace", &self.close_workspace),
            ("next_workspace", &self.next_workspace),
            ("prev_workspace", &self.prev_workspace),
            ("new_tab", &self.new_tab),
            ("close_tab", &self.close_tab),
            ("next_tab", &self.next_tab),
            ("prev_tab", &self.prev_tab),
            ("split_right", &self.split_right),
            ("split_down", &self.split_down),
            ("close_pane", &self.close_pane),
            ("next_pane", &self.next_pane),
            ("prev_pane", &self.prev_pane),
            ("toggle_sidebar", &self.toggle_sidebar),
            ("themes", &self.themes),
            ("palette", &self.palette),
            ("zoom", &self.zoom),
            ("paste_clipboard", &self.paste_clipboard),
            ("quit", &self.quit),
        ]
    }
}
