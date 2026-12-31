// SPDX-License-Identifier: GPL-3.0-or-later

//! Window background painting mode token.

use serde::{Deserialize, Serialize};

/// Window background rendering mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackgroundMode {
    /// Solid token background (default).
    #[default]
    Solid,
    /// Subtle vertical gradient derived from the background tokens.
    Gradient,
}

impl BackgroundMode {
    /// Stable configuration name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Gradient => "gradient",
        }
    }
}
