// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor blink style, shape and timing config.

use serde::{Deserialize, Serialize};

/// Cursor blink animation style shared with terminal rendering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CursorStyle {
    /// Smooth compression/expansion pulse inside the cell (default).
    #[default]
    Compress,
    /// Classic on/off blink.
    Blink,
    /// Steady cursor without animation.
    Steady,
    /// Inverse smooth expansion pulse.
    Expand,
}

/// Cursor shape compatible with Corvnox terminal shapes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CursorShape {
    /// Full block cursor.
    #[default]
    Block,
    /// Vertical bar cursor.
    Bar,
    /// Underline cursor.
    Underline,
}

/// Cursor config table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CursorConfig {
    /// Blink animation style.
    pub style: CursorStyle,
    /// Legacy blink toggle; `false` forces steady.
    pub blink: bool,
    /// Legacy cursor shape.
    pub shape: CursorShape,
    /// Blink period in milliseconds (`200..=5000`).
    pub blink_period_ms: u32,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            style: CursorStyle::Compress,
            blink: true,
            shape: CursorShape::Block,
            blink_period_ms: 1000,
        }
    }
}
