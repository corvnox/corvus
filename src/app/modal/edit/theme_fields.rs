// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme token field labels and effective value extraction.

use crate::config::ThemeConfig;

const THEME_FIELDS: [&str; 15] = [
    "background",
    "foreground",
    "cursor",
    "ui_background",
    "ui_foreground",
    "sidebar_bg",
    "border",
    "divider",
    "focus",
    "accent",
    "tab_active_bg",
    "tab_active_fg",
    "tab_inactive_fg",
    "selection_bg",
    "selection_fg",
];

/// Labels for the 15 theme token override fields.
#[must_use]
pub fn theme_token_labels() -> [&'static str; 15] {
    THEME_FIELDS
}

/// Current effective value of a theme token (override or preset).
#[must_use]
pub fn theme_token_value(theme: &ThemeConfig, index: usize) -> String {
    let spec = theme.preset.spec();
    let pick = |over: &Option<String>, base: &str| over.clone().unwrap_or_else(|| base.to_owned());
    match index {
        0 => pick(&theme.background, spec.background),
        1 => pick(&theme.foreground, spec.foreground),
        2 => pick(&theme.cursor, spec.cursor),
        3 => pick(&theme.ui_background, spec.ui_background),
        4 => pick(&theme.ui_foreground, spec.ui_foreground),
        5 => pick(&theme.sidebar_bg, spec.sidebar_bg),
        6 => pick(&theme.border, spec.border),
        7 => pick(&theme.divider, spec.divider),
        8 => pick(&theme.focus, spec.focus),
        9 => pick(&theme.accent, spec.accent),
        10 => pick(&theme.tab_active_bg, spec.tab_active_bg),
        11 => pick(&theme.tab_active_fg, spec.tab_active_fg),
        12 => pick(&theme.tab_inactive_fg, spec.tab_inactive_fg),
        13 => pick(&theme.selection_bg, spec.selection_bg),
        14 => pick(&theme.selection_fg, spec.selection_fg),
        _ => String::new(),
    }
}
