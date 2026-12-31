// SPDX-License-Identifier: GPL-3.0-or-later

//! ThemeConfig struct and defaults.

use serde::{Deserialize, Serialize};

use crate::theme::ThemePreset;

/// Theme selection and optional color token overrides.
///
/// Unset tokens resolve from the selected preset so `preset = "dracula"`
/// works without rewriting every token.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeConfig {
    /// Built-in preset name.
    pub preset: ThemePreset,
    /// Terminal/window background override (`#rrggbb`).
    pub background: Option<String>,
    /// Terminal foreground override.
    pub foreground: Option<String>,
    /// Terminal cursor override.
    pub cursor: Option<String>,
    /// Chrome background override.
    pub ui_background: Option<String>,
    /// Chrome foreground override.
    pub ui_foreground: Option<String>,
    /// Sidebar background override.
    pub sidebar_bg: Option<String>,
    /// Pane border/margin override (dark grey Berlin default).
    pub border: Option<String>,
    /// Split divider override.
    pub divider: Option<String>,
    /// Focus/accent override.
    pub focus: Option<String>,
    /// General accent override.
    pub accent: Option<String>,
    /// Active tab background override.
    pub tab_active_bg: Option<String>,
    /// Active tab foreground override.
    pub tab_active_fg: Option<String>,
    /// Inactive tab foreground override.
    pub tab_inactive_fg: Option<String>,
    /// Selection background override.
    pub selection_bg: Option<String>,
    /// Selection foreground override.
    pub selection_fg: Option<String>,
    /// Global window opacity (`0.2..=1.0`).
    pub opacity: f32,
    /// Corner radius in logical pixels.
    pub radius: u32,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            preset: ThemePreset::Berlin,
            background: None,
            foreground: None,
            cursor: None,
            ui_background: None,
            ui_foreground: None,
            sidebar_bg: None,
            border: None,
            divider: None,
            focus: None,
            accent: None,
            tab_active_bg: None,
            tab_active_fg: None,
            tab_inactive_fg: None,
            selection_bg: None,
            selection_fg: None,
            opacity: 1.0,
            radius: 8,
        }
    }
}
