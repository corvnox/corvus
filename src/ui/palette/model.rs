// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved straight-alpha colors used for chrome painting.

use window::ui::Color;

/// Resolved straight-alpha colors used for chrome painting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Palette {
    pub background: Color,
    pub chrome_bg: Color,
    pub sidebar_bg: Color,
    pub pane_bg: Color,
    pub modal_bg: Color,
    pub popup_bg: Color,
    pub workspace_bar_bg: Color,
    pub terminal_strip_bg: Color,
    pub sidebar_row_hover: Color,
    pub sidebar_row_selected: Color,
    pub border: Color,
    pub divider: Color,
    pub divider_hover: Color,
    pub divider_active: Color,
    pub fg: Color,
    pub muted: Color,
    pub disabled_fg: Color,
    pub accent: Color,
    pub indicator: Color,
    pub workspace_dot: Color,
    pub attention: Color,
    pub progress: Color,
    pub focus: Color,
    pub focus_ring: Color,
    pub tab_active_bg: Color,
    pub tab_active_fg: Color,
    pub tab_inactive_fg: Color,
    pub selection_bg: Color,
    pub selection_fg: Color,
    pub hover_overlay: Color,
    pub pressed_overlay: Color,
    pub drop_target: Color,
    pub drop_target_border: Color,
    pub danger: Color,
    pub warning: Color,
    pub success: Color,
    pub scrim: Color,
    pub shadow: Color,
    pub light: bool,
    pub gradient: bool,
    pub high_contrast: bool,
}
