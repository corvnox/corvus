// SPDX-License-Identifier: GPL-3.0-or-later

//! Window chrome geometry options.

use serde::{Deserialize, Serialize};

use super::Density;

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
    /// Sidebar/tree row density.
    pub density: Density,
    /// Rounded floating pane islands with gaps (default true).
    pub pane_islands: bool,
    /// Gap between pane islands in logical pixels.
    pub pane_gap: u32,
    /// Pane island corner radius in logical pixels.
    pub pane_radius: u32,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            sidebar_width: 224,
            tab_bar_height: 36,
            terminal_tab_height: 30,
            border_width: 1,
            divider_width: 4,
            show_sidebar: true,
            density: Density::Comfortable,
            pane_islands: true,
            pane_gap: 8,
            pane_radius: 12,
        }
    }
}
