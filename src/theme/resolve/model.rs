// SPDX-License-Identifier: GPL-3.0-or-later

//! ResolvedTheme struct holding all validated theme tokens.

use corvnox_types::Rgb8;

use crate::theme::BackgroundMode;

/// Fully resolved RGB tokens for painting Corvus chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(missing_docs)]
pub struct ResolvedTheme {
    pub background: Rgb8,
    pub ui_background: Rgb8,
    pub pane_bg: Rgb8,
    pub modal_bg: Rgb8,
    pub popup_bg: Rgb8,
    pub foreground: Rgb8,
    pub ui_foreground: Rgb8,
    pub cursor: Rgb8,
    pub tab_active_fg: Rgb8,
    pub tab_inactive_fg: Rgb8,
    pub selection_fg: Rgb8,
    pub disabled_fg: Rgb8,
    pub sidebar_bg: Rgb8,
    pub sidebar_row_hover: Rgb8,
    pub sidebar_row_selected: Rgb8,
    pub workspace_bar_bg: Rgb8,
    pub terminal_strip_bg: Rgb8,
    pub tab_active_bg: Rgb8,
    pub accent: Rgb8,
    pub indicator: Rgb8,
    pub workspace_dot: Rgb8,
    pub attention: Rgb8,
    pub progress: Rgb8,
    pub border: Rgb8,
    pub divider: Rgb8,
    pub divider_hover: Rgb8,
    pub divider_active: Rgb8,
    pub focus: Rgb8,
    pub focus_ring: Rgb8,
    pub selection_bg: Rgb8,
    pub hover_overlay: Rgb8,
    pub pressed_overlay: Rgb8,
    pub drop_target: Rgb8,
    pub drop_target_border: Rgb8,
    pub danger: Rgb8,
    pub warning: Rgb8,
    pub success: Rgb8,
    pub scrim: Rgb8,
    pub shadow: Rgb8,
    pub ansi: [Rgb8; 16],
    pub opacity: f32,
    pub radius: u32,
    pub divider_visual_width: u32,
    pub divider_radius: u32,
    pub background_mode: BackgroundMode,
    pub high_contrast: bool,
    pub preset_name: &'static str,
}
