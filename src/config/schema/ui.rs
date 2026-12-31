// SPDX-License-Identifier: GPL-3.0-or-later

//! UI chrome, font, layout and restore config schemas.

use serde::{Deserialize, Serialize};

/// Window chrome geometry options.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UiConfig {
    /// Sidebar width in logical pixels.
    pub sidebar_width: u32,
    /// Top workspace tab bar height in logical pixels.
    pub tab_bar_height: u32,
    /// Secondary terminal tab strip height in logical pixels.
    pub terminal_tab_height: u32,
    /// Pane border/margin width in logical pixels.
    pub border_width: u32,
    /// Split divider width in logical pixels.
    pub divider_width: u32,
    /// Default sidebar visibility on first run.
    pub show_sidebar: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            sidebar_width: 240,
            tab_bar_height: 38,
            terminal_tab_height: 32,
            border_width: 1,
            divider_width: 4,
            show_sidebar: true,
        }
    }
}

/// Terminal font and padding options.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontConfig {
    /// Logical font size in pixels.
    pub size: f32,
    /// Optional font family hint.
    pub family: Option<String>,
    /// Optional explicit font file path.
    pub path: Option<String>,
    /// Extra cell padding in logical pixels.
    pub padding: u32,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            size: 13.0,
            family: None,
            path: None,
            padding: 2,
        }
    }
}

/// Free split layout limits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LayoutConfig {
    /// Practical maximum panes per tab and workspace safety bound.
    pub max_panes: usize,
    /// Minimum usable pane size in logical pixels while dragging dividers.
    pub min_pane_px: u32,
    /// Divider hit-test thickness in physical pixels.
    pub divider_hit_px: i32,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            max_panes: 32,
            min_pane_px: 80,
            divider_hit_px: 6,
        }
    }
}

/// State restore preference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RestoreConfig {
    /// Restore tabs/layout/sessions from the separate state file at startup.
    pub enabled: bool,
}

impl Default for RestoreConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}
