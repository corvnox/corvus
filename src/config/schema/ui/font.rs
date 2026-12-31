// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal font and padding options.

use serde::{Deserialize, Serialize};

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
