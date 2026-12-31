// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme token override listing and clearing helpers.

use super::model::ThemeConfig;

impl ThemeConfig {
    /// All optional token overrides as (name, value) pairs.
    #[must_use]
    pub fn token_overrides(&self) -> Vec<(&'static str, Option<&str>)> {
        vec![
            ("background", self.background.as_deref()),
            ("foreground", self.foreground.as_deref()),
            ("cursor", self.cursor.as_deref()),
            ("ui_background", self.ui_background.as_deref()),
            ("ui_foreground", self.ui_foreground.as_deref()),
            ("sidebar_bg", self.sidebar_bg.as_deref()),
            ("border", self.border.as_deref()),
            ("divider", self.divider.as_deref()),
            ("focus", self.focus.as_deref()),
            ("accent", self.accent.as_deref()),
            ("tab_active_bg", self.tab_active_bg.as_deref()),
            ("tab_active_fg", self.tab_active_fg.as_deref()),
            ("tab_inactive_fg", self.tab_inactive_fg.as_deref()),
            ("selection_bg", self.selection_bg.as_deref()),
            ("selection_fg", self.selection_fg.as_deref()),
        ]
    }

    /// Clears every token override, reverting to the preset.
    pub fn clear_overrides(&mut self) {
        self.background = None;
        self.foreground = None;
        self.cursor = None;
        self.ui_background = None;
        self.ui_foreground = None;
        self.sidebar_bg = None;
        self.border = None;
        self.divider = None;
        self.focus = None;
        self.accent = None;
        self.tab_active_bg = None;
        self.tab_active_fg = None;
        self.tab_inactive_fg = None;
        self.selection_bg = None;
        self.selection_fg = None;
    }
}
