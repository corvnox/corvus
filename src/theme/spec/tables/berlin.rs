// SPDX-License-Identifier: GPL-3.0-or-later

//! Berlin preset token values.

use super::super::model::ThemeSpec;
use super::ansi::DARK_ANSI;

pub(crate) const BERLIN: ThemeSpec = ThemeSpec {
    background: "#0e0f12",
    ui_background: "#14161b",
    pane_bg: "#16181d",
    modal_bg: "#17191f",
    popup_bg: "#181b21",
    foreground: "#d7dbe3",
    ui_foreground: "#d7dbe3",
    cursor: "#e6e9ef",
    tab_active_fg: "#f0f2f6",
    tab_inactive_fg: "#8a909c",
    selection_fg: "#ffffff",
    disabled_fg: "#616773",
    sidebar_bg: "#121419",
    sidebar_row_hover: "#1b1e25",
    sidebar_row_selected: "#22252d",
    workspace_bar_bg: "#121419",
    terminal_strip_bg: "#13151a",
    tab_active_bg: "#1f222a",
    accent: "#8ab4f8",
    indicator: "#8ab4f8",
    workspace_dot: "#8ab4f8",
    attention: "#e5c07b",
    progress: "#98c379",
    border: "#2a2d36",
    divider: "#22252e",
    divider_hover: "#616a80",
    divider_active: "#8ab4f8",
    focus: "#8ab4f8",
    focus_ring: "#8ab4f8",
    selection_bg: "#2c3550",
    hover_overlay: "#1e2129",
    pressed_overlay: "#262a34",
    drop_target: "#1a2b3f",
    drop_target_border: "#6aa9ff",
    danger: "#f07178",
    warning: "#e5c07b",
    success: "#98c379",
    scrim: "#050608",
    shadow: "#000000",
    ansi: &DARK_ANSI,
};
