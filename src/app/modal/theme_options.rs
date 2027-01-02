// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme option rows (mode, presets pair, background mode, contrast).

use crate::config::ThemeConfig;
use crate::i18n::keys::theme_panel::options as k;
use crate::i18n::{Language, keys, text};
use crate::theme::{BackgroundMode, ThemeMode, ThemePreset};
/// Localized label for option row `index`.
#[must_use]
pub fn option_label(lang: Language, index: usize) -> &'static str {
    match index {
        0 => text(lang, k::THEME_OPTION_MODE),
        1 => text(lang, k::THEME_OPTION_LIGHT_PRESET),
        2 => text(lang, k::THEME_OPTION_DARK_PRESET),
        3 => text(lang, k::THEME_OPTION_BACKGROUND_MODE),
        _ => text(lang, k::THEME_OPTION_HIGH_CONTRAST),
    }
}

/// Localized display value for option row `index`.
#[must_use]
pub fn option_value(lang: Language, config: &ThemeConfig, index: usize) -> String {
    match index {
        0 => match config.mode {
            None => text(lang, k::THEME_MODE_PRESET).to_owned(),
            Some(ThemeMode::Dark) => text(lang, k::THEME_MODE_DARK).to_owned(),
            Some(ThemeMode::Light) => text(lang, k::THEME_MODE_LIGHT).to_owned(),
            Some(ThemeMode::Auto) => text(lang, k::THEME_MODE_AUTO).to_owned(),
        },
        1 => config.light_preset.label().to_owned(),
        2 => config.dark_preset.label().to_owned(),
        3 => match config.background_mode {
            BackgroundMode::Solid => text(lang, k::THEME_BACKGROUND_SOLID),
            BackgroundMode::Gradient => text(lang, k::THEME_BACKGROUND_GRADIENT),
        }
        .to_owned(),
        _ => text(
            lang,
            if config.high_contrast {
                keys::settings::SETTINGS_ON
            } else {
                keys::settings::SETTINGS_OFF
            },
        )
        .to_owned(),
    }
}

/// Cycles option row `index` to its next value.
pub fn cycle_option(config: &mut ThemeConfig, index: usize) {
    match index {
        0 => {
            config.mode = match config.mode {
                None => Some(ThemeMode::Dark),
                Some(ThemeMode::Dark) => Some(ThemeMode::Light),
                Some(ThemeMode::Light) => Some(ThemeMode::Auto),
                Some(ThemeMode::Auto) => None,
            };
        }
        1 => config.light_preset = config.light_preset.next(),
        2 => config.dark_preset = config.dark_preset.next(),
        3 => {
            config.background_mode = match config.background_mode {
                BackgroundMode::Solid => BackgroundMode::Gradient,
                BackgroundMode::Gradient => BackgroundMode::Solid,
            };
        }
        _ => config.high_contrast = !config.high_contrast,
    }
}

/// Candidate colors from built-in presets for the visual color picker.
#[must_use]
pub fn color_choices() -> Vec<String> {
    let mut choices: Vec<String> = Vec::new();
    for preset in ThemePreset::ALL {
        let spec = preset.spec();
        for hex in [
            spec.background,
            spec.ui_background,
            spec.sidebar_bg,
            spec.foreground,
            spec.accent,
            spec.selection_bg,
            spec.border,
            spec.tab_active_bg,
            spec.danger,
            spec.success,
            spec.attention,
            spec.progress,
        ] {
            if !choices.iter().any(|item| item == hex) {
                choices.push(hex.to_owned());
            }
        }
    }
    choices.truncate(10);
    choices
}
