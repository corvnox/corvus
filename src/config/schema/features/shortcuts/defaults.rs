// SPDX-License-Identifier: GPL-3.0-or-later

//! Default shortcut chord table.

use super::model::ShortcutsConfig;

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
            copy_selection: String::from("Ctrl+Shift+C"),
            copy_mode: String::from("Ctrl+Shift+Space"),
            search: String::from("Ctrl+Shift+F"),
            quick_open: String::from("Ctrl+P"),
            files: String::from("Ctrl+Shift+O"),
            launcher: String::from("Ctrl+Shift+A"),
            settings: String::from("Ctrl+Shift+,"),
            keymap: String::new(),
            welcome: String::from("F1"),
            fullscreen: String::from("F11"),
            zen: String::from("Ctrl+Shift+Z"),
            quit: String::from("Ctrl+Shift+Q"),
        }
    }
}
