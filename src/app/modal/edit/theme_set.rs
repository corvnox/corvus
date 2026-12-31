// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting theme token overrides.

use crate::config::ThemeConfig;

/// Sets a theme token override; empty clears it back to the preset.
///
/// Values are kept leniently while typing; config validation runs on save.
pub fn theme_set_token(theme: &mut ThemeConfig, index: usize, value: &str) -> Result<(), String> {
    let text = value.trim();
    let hex = (!text.is_empty()).then(|| text.to_ascii_lowercase());
    match index {
        0 => theme.background = hex,
        1 => theme.foreground = hex,
        2 => theme.cursor = hex,
        3 => theme.ui_background = hex,
        4 => theme.ui_foreground = hex,
        5 => theme.sidebar_bg = hex,
        6 => theme.border = hex,
        7 => theme.divider = hex,
        8 => theme.focus = hex,
        9 => theme.accent = hex,
        10 => theme.tab_active_bg = hex,
        11 => theme.tab_active_fg = hex,
        12 => theme.tab_inactive_fg = hex,
        13 => theme.selection_bg = hex,
        14 => theme.selection_fg = hex,
        _ => return Err("token desconocido".into()),
    }
    Ok(())
}
