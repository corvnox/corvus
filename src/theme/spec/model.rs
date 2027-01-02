// SPDX-License-Identifier: GPL-3.0-or-later

//! ThemeSpec struct and preset lookup.

use super::super::preset::ThemePreset;
use super::tables::{BERLIN, DRACULA, LONDON, NORD, PAPER, SOLARIZED};

/// Hex color tokens for one preset.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct ThemeSpec {
    pub background: &'static str,
    pub ui_background: &'static str,
    pub pane_bg: &'static str,
    pub modal_bg: &'static str,
    pub popup_bg: &'static str,
    pub foreground: &'static str,
    pub ui_foreground: &'static str,
    pub cursor: &'static str,
    pub tab_active_fg: &'static str,
    pub tab_inactive_fg: &'static str,
    pub selection_fg: &'static str,
    pub disabled_fg: &'static str,
    pub sidebar_bg: &'static str,
    pub sidebar_row_hover: &'static str,
    pub sidebar_row_selected: &'static str,
    pub workspace_bar_bg: &'static str,
    pub terminal_strip_bg: &'static str,
    pub tab_active_bg: &'static str,
    pub accent: &'static str,
    pub indicator: &'static str,
    pub workspace_dot: &'static str,
    pub attention: &'static str,
    pub progress: &'static str,
    pub border: &'static str,
    pub divider: &'static str,
    pub divider_hover: &'static str,
    pub divider_active: &'static str,
    pub focus: &'static str,
    pub focus_ring: &'static str,
    pub selection_bg: &'static str,
    pub hover_overlay: &'static str,
    pub pressed_overlay: &'static str,
    pub drop_target: &'static str,
    pub drop_target_border: &'static str,
    pub danger: &'static str,
    pub warning: &'static str,
    pub success: &'static str,
    pub scrim: &'static str,
    pub shadow: &'static str,
    pub ansi: &'static [&'static str; 16],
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
            Self::Nord => &NORD,
            Self::Paper => &PAPER,
        }
    }
}
