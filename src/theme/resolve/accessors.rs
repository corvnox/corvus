// SPDX-License-Identifier: GPL-3.0-or-later

//! ResolvedTheme accessors and renderer/session overrides.

use corvnox_render::Theme;
use corvnox_session::TerminalColors;

use crate::config::ThemeConfig;

use super::model::ResolvedTheme;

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
    pub fn preset_label(&self) -> &'static str {
        self.preset_name
    }
}
