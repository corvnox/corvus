// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar/row visual density setting.

use serde::{Deserialize, Serialize};

/// Sidebar/row visual density.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Density {
    /// Comfortable default spacing.
    #[default]
    Comfortable,
    /// Compact rows for dense setups.
    Compact,
}
