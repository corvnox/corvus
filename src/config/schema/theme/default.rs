// SPDX-License-Identifier: GPL-3.0-or-later

//! ThemeConfig defaults.

use crate::theme::{BackgroundMode, ThemePreset};

use super::model::ThemeConfig;

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: ThemePreset::Berlin,
            mode: None,
            light_preset: ThemePreset::Paper,
            dark_preset: ThemePreset::Berlin,
            ansi: std::collections::BTreeMap::new(),
            background: None,
            ui_background: None,
            pane_bg: None,
            modal_bg: None,
            popup_bg: None,
            foreground: None,
            ui_foreground: None,
            cursor: None,
            tab_active_fg: None,
            tab_inactive_fg: None,
            selection_fg: None,
            disabled_fg: None,
            sidebar_bg: None,
            sidebar_row_hover: None,
            sidebar_row_selected: None,
            workspace_bar_bg: None,
            terminal_strip_bg: None,
            tab_active_bg: None,
            accent: None,
            indicator: None,
            workspace_dot: None,
            attention: None,
            progress: None,
            border: None,
            divider: None,
            divider_hover: None,
            divider_active: None,
            focus: None,
            focus_ring: None,
            selection_bg: None,
            hover_overlay: None,
            pressed_overlay: None,
            drop_target: None,
            drop_target_border: None,
            danger: None,
            warning: None,
            success: None,
            scrim: None,
            shadow: None,
            opacity: 1.0,
            radius: 10,
            divider_visual_width: 1,
            divider_radius: 0,
            background_mode: BackgroundMode::Solid,
            high_contrast: false,
        }
    }
}
