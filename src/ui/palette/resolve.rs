// SPDX-License-Identifier: GPL-3.0-or-later
//! Building the palette from resolved theme tokens.
use super::Palette;
use crate::theme::{BackgroundMode, ResolvedTheme};
use corvnox_types::Rgb8;
use window::ui::Color;
impl Palette {
    /// Builds the palette from resolved theme tokens.
    #[must_use]
    pub fn from_theme(theme: ResolvedTheme) -> Self {
        let background = color(theme.background);
        let light = background.is_light();
        let scrim = color(theme.scrim).with_alpha(if light { 90 } else { 150 });
        let shadow = color(theme.shadow).with_alpha(if light { 50 } else { 140 });
        let mut palette = Self {
            background,
            chrome_bg: color(theme.ui_background),
            sidebar_bg: color(theme.sidebar_bg),
            pane_bg: color(theme.island_surface()),
            modal_bg: color(theme.modal_bg),
            popup_bg: color(theme.popup_bg),
            workspace_bar_bg: color(theme.workspace_bar_bg),
            terminal_strip_bg: color(theme.terminal_strip_bg),
            sidebar_row_hover: color(theme.sidebar_row_hover),
            sidebar_row_selected: color(theme.sidebar_row_selected),
            border: color(theme.border),
            divider: color(theme.divider),
            divider_hover: color(theme.divider_hover),
            divider_active: color(theme.divider_active),
            fg: color(theme.ui_foreground),
            muted: color(theme.tab_inactive_fg),
            disabled_fg: color(theme.disabled_fg),
            accent: color(theme.accent),
            indicator: color(theme.indicator),
            workspace_dot: color(theme.workspace_dot),
            attention: color(theme.attention),
            progress: color(theme.progress),
            focus: color(theme.focus),
            focus_ring: color(theme.focus_ring),
            tab_active_bg: color(theme.tab_active_bg),
            tab_active_fg: color(theme.tab_active_fg),
            tab_inactive_fg: color(theme.tab_inactive_fg),
            selection_bg: color(theme.selection_bg),
            selection_fg: color(theme.selection_fg),
            hover_overlay: color(theme.hover_overlay),
            pressed_overlay: color(theme.pressed_overlay),
            drop_target: color(theme.drop_target),
            drop_target_border: color(theme.drop_target_border),
            danger: color(theme.danger),
            warning: color(theme.warning),
            success: color(theme.success),
            scrim,
            shadow,
            light,
            gradient: theme.background_mode == BackgroundMode::Gradient,
            high_contrast: theme.high_contrast,
        };
        if theme.high_contrast {
            palette = palette.apply_high_contrast();
        }
        palette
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
    /// Hover row background token.
    #[must_use]
    pub const fn row_hover(self) -> Color {
        self.sidebar_row_hover
    }

    /// Selected row background token.
    #[must_use]
    pub const fn row_selected(self) -> Color {
        self.sidebar_row_selected
    }
}

fn color(rgb: Rgb8) -> Color {
    Color::from_rgb(rgb)
}
