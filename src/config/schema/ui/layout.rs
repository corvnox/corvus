// SPDX-License-Identifier: GPL-3.0-or-later

//! Split layout limits and restore preference schemas.

use serde::{Deserialize, Serialize};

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
