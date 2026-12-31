// SPDX-License-Identifier: GPL-3.0-or-later

//! High-contrast palette strengthening for opaque, clearly separated states.

use super::Palette;

impl Palette {
    /// Strengthens muted/border/indicator tokens and scrim for high contrast.
    #[must_use]
    pub fn apply_high_contrast(mut self) -> Self {
        let focus = self.focus_ring;
        let fg = self.fg;
        self.muted = fg;
        self.tab_inactive_fg = fg;
        self.disabled_fg = fg;
        self.border = focus;
        self.divider = focus;
        self.indicator = focus;
        self.workspace_dot = focus;
        self.accent = focus;
        self.hover_overlay = self.pressed_overlay;
        self.drop_target_border = focus;
        self.scrim = self.scrim.with_alpha(210);
        self
    }
}
