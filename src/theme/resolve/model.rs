// SPDX-License-Identifier: GPL-3.0-or-later

//! ResolvedTheme struct accessors and renderer overrides.

use corvnox_render::Theme;
use corvnox_session::TerminalColors;
use corvnox_types::Rgb8;

use crate::config::ThemeConfig;

/// Fully resolved RGB tokens for painting Corvus chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedTheme {
    /// Terminal/window background.
    pub background: Rgb8,
    /// Terminal foreground.
    pub foreground: Rgb8,
    /// Terminal cursor.
    pub cursor: Rgb8,
    /// Chrome background.
    pub ui_background: Rgb8,
    /// Chrome foreground.
    pub ui_foreground: Rgb8,
    /// Sidebar background.
    pub sidebar_bg: Rgb8,
    /// Pane border/margin color.
    pub border: Rgb8,
    /// Split divider color.
    pub divider: Rgb8,
    /// Focus ring/accent color.
    pub focus: Rgb8,
    /// UI accent color.
    pub accent: Rgb8,
    /// Active tab background.
    pub tab_active_bg: Rgb8,
    /// Active tab foreground.
    pub tab_active_fg: Rgb8,
    /// Inactive tab foreground.
    pub tab_inactive_fg: Rgb8,
    /// Selection background.
    pub selection_bg: Rgb8,
    /// Selection foreground.
    pub selection_fg: Rgb8,
    /// Global window opacity (0.2..=1.0).
    pub opacity: f32,
    /// Corner radius in logical pixels.
    pub radius: u32,
    /// Stable preset name used in status display.
    pub preset_name: &'static str,
}

impl ResolvedTheme {
    /// Terminal renderer theme overrides.
    #[must_use]
    pub const fn render_theme(self) -> Theme {
        Theme {
            background: Some(self.background),
            foreground: Some(self.foreground),
            cursor: Some(self.cursor),
        }
    }

    /// Initial terminal colors passed when spawning panes.
    #[must_use]
    pub const fn terminal_colors(self) -> TerminalColors {
        TerminalColors {
            foreground: Some(self.foreground),
            background: Some(self.background),
            cursor: Some(self.cursor),
            ansi: [None; 16],
        }
    }

    /// Default Berlin resolved tokens.
    #[must_use]
    pub fn berlin() -> Self {
        Self::resolve(&ThemeConfig::default())
    }

    /// Human preset label for status display.
    #[must_use]
    pub const fn preset_label(&self) -> &'static str {
        self.preset_name
    }
}
