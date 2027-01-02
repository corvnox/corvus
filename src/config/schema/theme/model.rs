// SPDX-License-Identifier: GPL-3.0-or-later

//! ThemeConfig struct and serde schema.

use serde::{Deserialize, Serialize};

use crate::theme::{BackgroundMode, ThemeMode, ThemePreset};

/// Theme selection, optional color overrides and visual options.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[allow(missing_docs)]
pub struct ThemeConfig {
    pub preset: ThemePreset,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<ThemeMode>,
    pub light_preset: ThemePreset,
    pub dark_preset: ThemePreset,
    pub ansi: std::collections::BTreeMap<String, String>,
    pub background: Option<String>,
    pub ui_background: Option<String>,
    pub pane_bg: Option<String>,
    pub modal_bg: Option<String>,
    pub popup_bg: Option<String>,
    pub foreground: Option<String>,
    pub ui_foreground: Option<String>,
    pub cursor: Option<String>,
    pub tab_active_fg: Option<String>,
    pub tab_inactive_fg: Option<String>,
    pub selection_fg: Option<String>,
    pub disabled_fg: Option<String>,
    pub sidebar_bg: Option<String>,
    pub sidebar_row_hover: Option<String>,
    pub sidebar_row_selected: Option<String>,
    pub workspace_bar_bg: Option<String>,
    pub terminal_strip_bg: Option<String>,
    pub tab_active_bg: Option<String>,
    pub accent: Option<String>,
    pub indicator: Option<String>,
    pub workspace_dot: Option<String>,
    pub attention: Option<String>,
    pub progress: Option<String>,
    pub border: Option<String>,
    pub divider: Option<String>,
    pub divider_hover: Option<String>,
    pub divider_active: Option<String>,
    pub focus: Option<String>,
    pub focus_ring: Option<String>,
    pub selection_bg: Option<String>,
    pub hover_overlay: Option<String>,
    pub pressed_overlay: Option<String>,
    pub drop_target: Option<String>,
    pub drop_target_border: Option<String>,
    pub danger: Option<String>,
    pub warning: Option<String>,
    pub success: Option<String>,
    pub scrim: Option<String>,
    pub shadow: Option<String>,
    pub opacity: f32,
    pub radius: u32,
    pub divider_visual_width: u32,
    pub divider_radius: u32,
    pub background_mode: BackgroundMode,
    /// Force opaque, high-contrast chrome states.
    pub high_contrast: bool,
}
