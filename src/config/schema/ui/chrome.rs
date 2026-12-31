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
            density: Density::Comfortable,
        }
    }
}
