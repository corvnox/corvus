// SPDX-License-Identifier: GPL-3.0-or-later

//! ResolvedTheme accessors and renderer/session overrides.

use corvnox_render::Theme;
use corvnox_session::TerminalColors;

use crate::config::ThemeConfig;
use crate::theme::contrast::luminance;

use super::model::ResolvedTheme;

impl ResolvedTheme {
    /// Elevated pane-island card surface distinct from the window backdrop.
    #[must_use]
    pub fn island_surface(self) -> corvnox_types::Rgb8 {
        if self.pane_bg != self.background {
            return self.pane_bg;
        }
        let percent = if luminance(self.background) < 0.3 {
            8
        } else {
            4
        };
        let mix = |base: u8, accent: u8| -> u8 {
            let base = u32::from(base);
            let accent = u32::from(accent);
            u8::try_from((base * (100 - percent) + accent * percent) / 100).unwrap_or(base as u8)
        };
        corvnox_types::Rgb8::new(
            mix(self.pane_bg.r, self.foreground.r),
            mix(self.pane_bg.g, self.foreground.g),
            mix(self.pane_bg.b, self.foreground.b),
        )
    }

    /// Terminal renderer theme overrides.
    #[must_use]
    pub fn render_theme(self) -> Theme {
        Theme {
            background: Some(self.island_surface()),
            foreground: Some(self.foreground),
            cursor: Some(self.cursor),
        }
    }

    /// Initial terminal colors passed when spawning panes.
    #[must_use]
    pub fn terminal_colors(self) -> TerminalColors {
        TerminalColors {
            foreground: Some(self.foreground),
            background: Some(self.island_surface()),
            cursor: Some(self.cursor),
            ansi: self.ansi.map(Some),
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
