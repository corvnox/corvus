// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the palette from resolved theme tokens.

use corvnox_types::Rgb8;
use window::ui::Color;

use crate::theme::ResolvedTheme;

use super::Palette;

impl Palette {
    /// Builds the palette from resolved theme tokens.
    #[must_use]
    pub fn from_theme(theme: ResolvedTheme) -> Self {
        let background = color(theme.background);
        let fg = color(theme.ui_foreground);
        let sidebar_bg = color(theme.sidebar_bg);
        Self {
            background,
            chrome_bg: color(theme.ui_background),
            sidebar_bg,
            border: color(theme.border),
            divider: color(theme.divider),
            fg,
            muted: fg.mix(sidebar_bg, 42),
            accent: color(theme.accent),
            focus: color(theme.focus),
            tab_active_bg: color(theme.tab_active_bg),
            tab_active_fg: color(theme.tab_active_fg),
            tab_inactive_fg: color(theme.tab_inactive_fg),
            selection_bg: color(theme.selection_bg),
            selection_fg: color(theme.selection_fg),
            danger: Color::rgb(255, 107, 107),
            warning: Color::rgb(255, 200, 87),
            success: Color::rgb(120, 220, 140),
            scrim: Color::rgba(0, 0, 0, if background.is_light() { 90 } else { 150 }),
            shadow: Color::rgba(0, 0, 0, if background.is_light() { 50 } else { 140 }),
            light: background.is_light(),
        }
    }

    /// Recessed control background derived from the sidebar panel.
    #[must_use]
    pub fn control_bg(self) -> Color {
        if self.light {
            self.sidebar_bg.mix(Color::BLACK, 8)
        } else {
            self.sidebar_bg.mix(Color::WHITE, 8)
        }
    }

    /// Hover/selected row background.
    #[must_use]
    pub fn row_hover(self) -> Color {
        if self.light {
            self.sidebar_bg.mix(Color::BLACK, 10)
        } else {
            self.sidebar_bg.mix(Color::WHITE, 12)
        }
    }
}

fn color(rgb: Rgb8) -> Color {
    Color::from_rgb(rgb)
}
