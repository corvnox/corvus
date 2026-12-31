// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme token field labels and effective value extraction.

use crate::config::{TOKEN_NAMES, ThemeConfig, set_token, token_value};

/// Labels for theme token override fields.
#[must_use]
pub fn theme_token_labels() -> &'static [&'static str] {
    &TOKEN_NAMES
}

/// Current effective value of a theme token (override or preset).
#[must_use]
pub fn theme_token_value(theme: &ThemeConfig, index: usize) -> String {
    token_value(theme, index)
}

/// Sets a theme token override from panel text.
pub fn theme_apply_token(theme: &mut ThemeConfig, index: usize, value: &str) -> Result<(), String> {
    set_token(theme, index, value)
}
