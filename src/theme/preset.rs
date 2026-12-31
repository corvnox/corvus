// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvus theme presets compatible with Corvnox Berlin defaults.

use serde::{Deserialize, Serialize};

/// Built-in Corvus theme presets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreset {
    /// Berlin monochrome dark palette with dark grey borders (default).
    #[default]
    #[serde(alias = "default")]
    Berlin,
    /// London monochrome light palette.
    #[serde(alias = "light")]
    London,
    /// Dracula palette.
    #[serde(alias = "darcula")]
    Dracula,
    /// Solarized dark palette.
    #[serde(alias = "solarized_dark")]
    SolarizedDark,
    /// Nord dark palette.
    Nord,
    /// Paper light palette.
    Paper,
}

impl ThemePreset {
    /// Every preset in display order.
    pub const ALL: [Self; 6] = [
        Self::Berlin,
        Self::London,
        Self::Dracula,
        Self::SolarizedDark,
        Self::Nord,
        Self::Paper,
    ];

    /// Stable configuration name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Berlin => "berlin",
            Self::London => "london",
            Self::Dracula => "dracula",
            Self::SolarizedDark => "solarized-dark",
            Self::Nord => "nord",
            Self::Paper => "paper",
        }
    }

    /// Human label for the theme panel.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Berlin => "Berlin",
            Self::London => "London",
            Self::Dracula => "Dracula",
            Self::SolarizedDark => "Solarized Dark",
            Self::Nord => "Nord",
            Self::Paper => "Paper",
        }
    }

    /// Parses a preset name with aliases.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "berlin" | "default" => Some(Self::Berlin),
            "london" | "light" => Some(Self::London),
            "dracula" | "darcula" => Some(Self::Dracula),
            "solarized-dark" | "solarized_dark" | "solarizeddark" => Some(Self::SolarizedDark),
            "nord" => Some(Self::Nord),
            "paper" => Some(Self::Paper),
            _ => None,
        }
    }

    /// Next preset in the panel cycle.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Berlin => Self::London,
            Self::London => Self::Dracula,
            Self::Dracula => Self::SolarizedDark,
            Self::SolarizedDark => Self::Nord,
            Self::Nord => Self::Paper,
            Self::Paper => Self::Berlin,
        }
    }
}
