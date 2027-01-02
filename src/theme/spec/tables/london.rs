// SPDX-License-Identifier: GPL-3.0-or-later

//! London preset token values.

use super::super::model::ThemeSpec;
use super::ansi::LIGHT_ANSI;

pub(crate) const LONDON: ThemeSpec = ThemeSpec {
    background: "#ffffff",
    ui_background: "#f2f2f2",
    pane_bg: "#ffffff",
    modal_bg: "#fafafa",
    popup_bg: "#ffffff",
    foreground: "#333333",
    ui_foreground: "#333333",
    cursor: "#555555",
    tab_active_fg: "#222222",
    tab_inactive_fg: "#555555",
    selection_fg: "#ffffff",
    disabled_fg: "#6a6a6a",
    sidebar_bg: "#e9e9e9",
    sidebar_row_hover: "#dcdcdc",
    sidebar_row_selected: "#d0d0d0",
    workspace_bar_bg: "#f2f2f2",
    terminal_strip_bg: "#efefef",
    tab_active_bg: "#ffffff",
    accent: "#555555",
    indicator: "#333333",
    workspace_dot: "#333333",
    attention: "#8a5a00",
    progress: "#1f6b32",
    border: "#aaaaaa",
    divider: "#c8c8c8",
    divider_hover: "#8a8a8a",
    divider_active: "#333333",
    focus: "#333333",
    focus_ring: "#333333",
    selection_bg: "#555555",
    hover_overlay: "#e2e2e2",
    pressed_overlay: "#d6d6d6",
    drop_target: "#d8e8f8",
    drop_target_border: "#1f5f99",
    danger: "#b42318",
    warning: "#8a5a00",
    success: "#1f6b32",
    scrim: "#000000",
    shadow: "#000000",
    ansi: &LIGHT_ANSI,
};
