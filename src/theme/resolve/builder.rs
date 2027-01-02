// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolving preset tokens overlaid with explicit config overrides.

use corvnox_types::Rgb8;

use crate::config::ThemeConfig;
use crate::platform::SystemAppearance;
use crate::theme::{ThemeMode, ThemePreset, parse_hex};

use super::model::ResolvedTheme;

impl ResolvedTheme {
    /// Resolves preset tokens overlaid with explicit config overrides.
    #[must_use]
    pub fn resolve(config: &ThemeConfig) -> Self {
        Self::resolve_with_appearance(config, SystemAppearance::Unknown)
    }

    /// Resolves using the explicit dark/light/auto mode and OS appearance.
    #[must_use]
    pub fn resolve_with_appearance(config: &ThemeConfig, appearance: SystemAppearance) -> Self {
        let preset = effective_preset(config, appearance);
        let spec = preset.spec();
        let c = |over: &Option<String>, base: &str| -> Rgb8 {
            let raw = over.as_deref().unwrap_or(base);
            let rgb = parse_hex(raw)
                .or_else(|| parse_hex(base))
                .unwrap_or([0, 0, 0]);
            Rgb8::new(rgb[0], rgb[1], rgb[2])
        };
        Self {
            background: c(&config.background, spec.background),
            ui_background: c(&config.ui_background, spec.ui_background),
            pane_bg: c(&config.pane_bg, spec.pane_bg),
            modal_bg: c(&config.modal_bg, spec.modal_bg),
            popup_bg: c(&config.popup_bg, spec.popup_bg),
            foreground: c(&config.foreground, spec.foreground),
            ui_foreground: c(&config.ui_foreground, spec.ui_foreground),
            cursor: c(&config.cursor, spec.cursor),
            tab_active_fg: c(&config.tab_active_fg, spec.tab_active_fg),
            tab_inactive_fg: c(&config.tab_inactive_fg, spec.tab_inactive_fg),
            selection_fg: c(&config.selection_fg, spec.selection_fg),
            disabled_fg: c(&config.disabled_fg, spec.disabled_fg),
            sidebar_bg: c(&config.sidebar_bg, spec.sidebar_bg),
            sidebar_row_hover: c(&config.sidebar_row_hover, spec.sidebar_row_hover),
            sidebar_row_selected: c(&config.sidebar_row_selected, spec.sidebar_row_selected),
            workspace_bar_bg: c(&config.workspace_bar_bg, spec.workspace_bar_bg),
            terminal_strip_bg: c(&config.terminal_strip_bg, spec.terminal_strip_bg),
            tab_active_bg: c(&config.tab_active_bg, spec.tab_active_bg),
            accent: c(&config.accent, spec.accent),
            indicator: c(&config.indicator, spec.indicator),
            workspace_dot: c(&config.workspace_dot, spec.workspace_dot),
            attention: c(&config.attention, spec.attention),
            progress: c(&config.progress, spec.progress),
            border: c(&config.border, spec.border),
            divider: c(&config.divider, spec.divider),
            divider_hover: c(&config.divider_hover, spec.divider_hover),
            divider_active: c(&config.divider_active, spec.divider_active),
            focus: c(&config.focus, spec.focus),
            focus_ring: c(&config.focus_ring, spec.focus_ring),
            selection_bg: c(&config.selection_bg, spec.selection_bg),
            hover_overlay: c(&config.hover_overlay, spec.hover_overlay),
            pressed_overlay: c(&config.pressed_overlay, spec.pressed_overlay),
            drop_target: c(&config.drop_target, spec.drop_target),
            drop_target_border: c(&config.drop_target_border, spec.drop_target_border),
            danger: c(&config.danger, spec.danger),
            warning: c(&config.warning, spec.warning),
            success: c(&config.success, spec.success),
            scrim: c(&config.scrim, spec.scrim),
            shadow: c(&config.shadow, spec.shadow),
            ansi: std::array::from_fn(|index| {
                let over = config.ansi.get(&index.to_string()).cloned();
                c(&over, spec.ansi.get(index).copied().unwrap_or("#000000"))
            }),
            opacity: config.opacity.clamp(0.2, 1.0),
            radius: config.radius,
            divider_visual_width: config.divider_visual_width.clamp(1, 8),
            divider_radius: config.divider_radius.clamp(0, 8),
            background_mode: config.background_mode,
            high_contrast: config.high_contrast,
            preset_name: preset.as_str(),
        }
    }
}

/// Effective preset for the configured mode and OS appearance.
#[must_use]
pub fn effective_preset(config: &ThemeConfig, appearance: SystemAppearance) -> ThemePreset {
    match config.mode {
        None => config.preset,
        Some(ThemeMode::Dark) => config.dark_preset,
        Some(ThemeMode::Light) => config.light_preset,
        Some(ThemeMode::Auto) => match appearance {
            SystemAppearance::Light => config.light_preset,
            SystemAppearance::Dark | SystemAppearance::Unknown => config.dark_preset,
        },
    }
}
