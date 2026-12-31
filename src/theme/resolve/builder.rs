// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolving preset tokens overlaid with explicit config overrides.

use corvnox_types::Rgb8;

use crate::config::ThemeConfig;

use crate::theme::parse_hex;

use super::model::ResolvedTheme;

impl ResolvedTheme {
    /// Resolves preset tokens overlaid with explicit config overrides.
    #[must_use]
    pub fn resolve(config: &ThemeConfig) -> Self {
        let spec = config.preset.spec();
        let c = |over: &Option<String>, base: &str| -> Rgb8 {
            let raw = over.as_deref().unwrap_or(base);
            let rgb = parse_hex(raw)
                .or_else(|| parse_hex(base))
                .unwrap_or([0, 0, 0]);
            Rgb8::new(rgb[0], rgb[1], rgb[2])
        };
        Self {
            background: c(&config.background, spec.background),
            foreground: c(&config.foreground, spec.foreground),
            cursor: c(&config.cursor, spec.cursor),
            ui_background: c(&config.ui_background, spec.ui_background),
            ui_foreground: c(&config.ui_foreground, spec.ui_foreground),
            sidebar_bg: c(&config.sidebar_bg, spec.sidebar_bg),
            border: c(&config.border, spec.border),
            divider: c(&config.divider, spec.divider),
            focus: c(&config.focus, spec.focus),
            accent: c(&config.accent, spec.accent),
            tab_active_bg: c(&config.tab_active_bg, spec.tab_active_bg),
            tab_active_fg: c(&config.tab_active_fg, spec.tab_active_fg),
            tab_inactive_fg: c(&config.tab_inactive_fg, spec.tab_inactive_fg),
            selection_bg: c(&config.selection_bg, spec.selection_bg),
            selection_fg: c(&config.selection_fg, spec.selection_fg),
            opacity: config.opacity.clamp(0.2, 1.0),
            radius: config.radius,
            preset_name: config.preset.as_str(),
        }
    }
}
