// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut entry accessors and field setters.

use super::model::ShortcutsConfig;

impl ShortcutsConfig {
    /// Returns the chord for entry `index`, if in range.
    #[must_use]
    pub fn entry(&self, index: usize) -> Option<&str> {
        self.entries().get(index).map(|(_, chord)| *chord)
    }

    /// Sets the chord for entry `index`; returns `false` when out of range.
    pub fn set_entry(&mut self, index: usize, value: String) -> bool {
        let target = match index {
            0 => &mut self.new_workspace,
            1 => &mut self.close_workspace,
            2 => &mut self.next_workspace,
            3 => &mut self.prev_workspace,
            4 => &mut self.new_tab,
            5 => &mut self.close_tab,
            6 => &mut self.next_tab,
            7 => &mut self.prev_tab,
            8 => &mut self.split_right,
            9 => &mut self.split_down,
            10 => &mut self.close_pane,
            11 => &mut self.next_pane,
            12 => &mut self.prev_pane,
            13 => &mut self.toggle_sidebar,
            14 => &mut self.themes,
            15 => &mut self.palette,
            16 => &mut self.zoom,
            17 => &mut self.paste_clipboard,
            18 => &mut self.copy_selection,
            19 => &mut self.copy_mode,
            20 => &mut self.search,
            21 => &mut self.quick_open,
            22 => &mut self.files,
            23 => &mut self.launcher,
            24 => &mut self.settings,
            25 => &mut self.keymap,
            26 => &mut self.welcome,
            27 => &mut self.fullscreen,
            28 => &mut self.zen,
            29 => &mut self.quit,
            _ => return false,
        };
        *target = value;
        true
    }

    /// All configured bindings as (field name, chord string).
    #[must_use]
    pub fn entries(&self) -> [(&'static str, &str); 30] {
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
            ("copy_selection", &self.copy_selection),
            ("copy_mode", &self.copy_mode),
            ("search", &self.search),
            ("quick_open", &self.quick_open),
            ("files", &self.files),
            ("launcher", &self.launcher),
            ("settings", &self.settings),
            ("keymap", &self.keymap),
            ("welcome", &self.welcome),
            ("fullscreen", &self.fullscreen),
            ("zen", &self.zen),
            ("quit", &self.quit),
        ]
    }
}
