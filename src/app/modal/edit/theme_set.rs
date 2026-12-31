// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting theme token overrides.

use crate::app::modal::edit::theme_fields::theme_apply_token;
use crate::config::ThemeConfig;

/// Sets a theme token override; empty clears it back to the preset.
///
/// Values are kept leniently while typing; config validation runs on save.
pub fn theme_set_token(theme: &mut ThemeConfig, index: usize, value: &str) -> Result<(), String> {
    theme_apply_token(theme, index, value)
}
