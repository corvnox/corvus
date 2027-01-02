// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme token override listing and clearing helpers.

use super::model::ThemeConfig;

impl ThemeConfig {
    /// All optional token overrides as (name, value) pairs.
    #[must_use]
    pub fn token_overrides(&self) -> Vec<(&'static str, Option<&str>)> {
        vec![
            ("background", self.background.as_deref()),
            ("ui_background", self.ui_background.as_deref()),
            ("pane_bg", self.pane_bg.as_deref()),
            ("modal_bg", self.modal_bg.as_deref()),
            ("popup_bg", self.popup_bg.as_deref()),
            ("foreground", self.foreground.as_deref()),
            ("ui_foreground", self.ui_foreground.as_deref()),
            ("cursor", self.cursor.as_deref()),
            ("tab_active_fg", self.tab_active_fg.as_deref()),
            ("tab_inactive_fg", self.tab_inactive_fg.as_deref()),
            ("selection_fg", self.selection_fg.as_deref()),
            ("disabled_fg", self.disabled_fg.as_deref()),
            ("sidebar_bg", self.sidebar_bg.as_deref()),
            ("sidebar_row_hover", self.sidebar_row_hover.as_deref()),
            ("sidebar_row_selected", self.sidebar_row_selected.as_deref()),
            ("workspace_bar_bg", self.workspace_bar_bg.as_deref()),
            ("terminal_strip_bg", self.terminal_strip_bg.as_deref()),
            ("tab_active_bg", self.tab_active_bg.as_deref()),
            ("accent", self.accent.as_deref()),
            ("indicator", self.indicator.as_deref()),
            ("workspace_dot", self.workspace_dot.as_deref()),
            ("attention", self.attention.as_deref()),
            ("progress", self.progress.as_deref()),
            ("border", self.border.as_deref()),
            ("divider", self.divider.as_deref()),
            ("divider_hover", self.divider_hover.as_deref()),
            ("divider_active", self.divider_active.as_deref()),
            ("focus", self.focus.as_deref()),
            ("focus_ring", self.focus_ring.as_deref()),
            ("selection_bg", self.selection_bg.as_deref()),
            ("hover_overlay", self.hover_overlay.as_deref()),
            ("pressed_overlay", self.pressed_overlay.as_deref()),
            ("drop_target", self.drop_target.as_deref()),
            ("drop_target_border", self.drop_target_border.as_deref()),
            ("danger", self.danger.as_deref()),
            ("warning", self.warning.as_deref()),
            ("success", self.success.as_deref()),
            ("scrim", self.scrim.as_deref()),
            ("shadow", self.shadow.as_deref()),
        ]
    }

    /// Clears every token override, reverting to the preset.
    pub fn clear_overrides(&mut self) {
        self.background = None;
        self.ui_background = None;
        self.pane_bg = None;
        self.modal_bg = None;
        self.popup_bg = None;
        self.foreground = None;
        self.ui_foreground = None;
        self.cursor = None;
        self.tab_active_fg = None;
        self.tab_inactive_fg = None;
        self.selection_fg = None;
        self.disabled_fg = None;
        self.sidebar_bg = None;
        self.sidebar_row_hover = None;
        self.sidebar_row_selected = None;
        self.workspace_bar_bg = None;
        self.terminal_strip_bg = None;
        self.tab_active_bg = None;
        self.accent = None;
        self.indicator = None;
        self.workspace_dot = None;
        self.attention = None;
        self.progress = None;
        self.border = None;
        self.divider = None;
        self.divider_hover = None;
        self.divider_active = None;
        self.focus = None;
        self.focus_ring = None;
        self.selection_bg = None;
        self.hover_overlay = None;
        self.pressed_overlay = None;
        self.drop_target = None;
        self.drop_target_border = None;
        self.danger = None;
        self.warning = None;
        self.success = None;
        self.scrim = None;
        self.shadow = None;
        self.ansi.clear();
    }
}
