// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolved straight-alpha colors used for chrome painting.

use window::ui::Color;

/// Resolved straight-alpha colors used for chrome painting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Terminal/window background.
    pub background: Color,
    /// Tab/status chrome background.
    pub chrome_bg: Color,
    /// Sidebar panel background.
    pub sidebar_bg: Color,
    /// Pane border/margin color (dark grey Berlin default).
    pub border: Color,
    /// Split divider color.
    pub divider: Color,
    /// Primary text.
    pub fg: Color,
    /// Muted secondary text.
    pub muted: Color,
    /// Accent color.
    pub accent: Color,
    /// Focus ring color.
    pub focus: Color,
    /// Active tab background.
    pub tab_active_bg: Color,
    /// Active tab foreground.
    pub tab_active_fg: Color,
    /// Inactive tab foreground.
    pub tab_inactive_fg: Color,
    /// Selection background.
    pub selection_bg: Color,
    /// Selection foreground.
    pub selection_fg: Color,
    /// Danger/destructive accent.
    pub danger: Color,
    /// Warning accent.
    pub warning: Color,
    /// Success accent.
    pub success: Color,
    /// Modal dim scrim.
    pub scrim: Color,
    /// Popup shadow color.
    pub shadow: Color,
    /// Whether the background is light.
    pub light: bool,
}
