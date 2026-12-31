// SPDX-License-Identifier: GPL-3.0-or-later

//! Setting theme token overrides by index.

use super::super::model::ThemeConfig;

/// Sets a theme token override by index; empty clears it back to the preset.
pub fn set_token(theme: &mut ThemeConfig, index: usize, value: &str) -> Result<(), String> {
    let text = value.trim();
    let hex = (!text.is_empty()).then(|| text.to_ascii_lowercase());
    match index {
        0 => theme.background = hex,
        1 => theme.ui_background = hex,
        2 => theme.pane_bg = hex,
        3 => theme.modal_bg = hex,
        4 => theme.popup_bg = hex,
        5 => theme.foreground = hex,
        6 => theme.ui_foreground = hex,
        7 => theme.cursor = hex,
        8 => theme.tab_active_fg = hex,
        9 => theme.tab_inactive_fg = hex,
        10 => theme.selection_fg = hex,
        11 => theme.disabled_fg = hex,
        12 => theme.sidebar_bg = hex,
        13 => theme.sidebar_row_hover = hex,
        14 => theme.sidebar_row_selected = hex,
        15 => theme.workspace_bar_bg = hex,
        16 => theme.terminal_strip_bg = hex,
        17 => theme.tab_active_bg = hex,
        18 => theme.accent = hex,
        19 => theme.indicator = hex,
        20 => theme.workspace_dot = hex,
        21 => theme.attention = hex,
        22 => theme.progress = hex,
        23 => theme.border = hex,
        24 => theme.divider = hex,
        25 => theme.divider_hover = hex,
        26 => theme.divider_active = hex,
        27 => theme.focus = hex,
        28 => theme.focus_ring = hex,
        29 => theme.selection_bg = hex,
        30 => theme.hover_overlay = hex,
        31 => theme.pressed_overlay = hex,
        32 => theme.drop_target = hex,
        33 => theme.drop_target_border = hex,
        34 => theme.danger = hex,
        35 => theme.warning = hex,
        36 => theme.success = hex,
        37 => theme.scrim = hex,
        38 => theme.shadow = hex,
        _ => return Err("token desconocido".into()),
    }
    Ok(())
}
