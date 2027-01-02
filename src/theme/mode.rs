// SPDX-License-Identifier: GPL-3.0-or-later

//! Explicit dark/light/auto theme mode selection.

use serde::{Deserialize, Serialize};

/// Theme appearance selection mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    /// Always use `dark_preset`.
    Dark,
    /// Always use `light_preset`.
    Light,
    /// Follow the OS appearance, falling back to `dark_preset`.
    Auto,
}

impl ThemeMode {
    /// Stable configuration name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Auto => "auto",
        }
    }
}
