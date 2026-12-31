// SPDX-License-Identifier: GPL-3.0-or-later

//! ThemeSpec struct and preset lookup.

use super::super::preset::ThemePreset;
use super::tables::{BERLIN, DRACULA, LONDON, SOLARIZED};

/// Hex color tokens for one preset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeSpec {
    /// Terminal/window background.
    pub background: &'static str,
    /// Terminal foreground.
    pub foreground: &'static str,
    /// Terminal cursor.
    pub cursor: &'static str,
    /// Chrome background (tab bar).
    pub ui_background: &'static str,
    /// Chrome foreground.
    pub ui_foreground: &'static str,
    /// Sidebar background.
    pub sidebar_bg: &'static str,
    /// Pane border / margin color (dark grey by default).
    pub border: &'static str,
    /// Split divider color.
    pub divider: &'static str,
    /// Focus ring / active tab accent.
    pub focus: &'static str,
    /// General UI accent.
    pub accent: &'static str,
    /// Active tab background.
    pub tab_active_bg: &'static str,
    /// Active tab foreground.
    pub tab_active_fg: &'static str,
    /// Inactive tab text.
    pub tab_inactive_fg: &'static str,
    /// Selection background.
    pub selection_bg: &'static str,
    /// Selection foreground.
    pub selection_fg: &'static str,
}

impl ThemePreset {
    /// Returns the preset token table.
    #[must_use]
    pub const fn spec(self) -> &'static ThemeSpec {
        match self {
            Self::Berlin => &BERLIN,
            Self::London => &LONDON,
            Self::Dracula => &DRACULA,
            Self::SolarizedDark => &SOLARIZED,
        }
    }
}
