// SPDX-License-Identifier: GPL-3.0-or-later

//! Dracula preset token values.

use super::super::model::ThemeSpec;
use super::ansi::DARK_ANSI;

pub(crate) const DRACULA: ThemeSpec = ThemeSpec {
    background: "#282a36",
    ui_background: "#21222c",
    pane_bg: "#282a36",
    modal_bg: "#21222c",
    popup_bg: "#2b2d3a",
    foreground: "#f8f8f2",
    ui_foreground: "#f8f8f2",
    cursor: "#f8f8f2",
    tab_active_fg: "#ffffff",
    tab_inactive_fg: "#a4a8bf",
    selection_fg: "#f8f8f2",
    disabled_fg: "#7b7f96",
    sidebar_bg: "#1e1f29",
    sidebar_row_hover: "#2a2c3a",
    sidebar_row_selected: "#343746",
    workspace_bar_bg: "#21222c",
    terminal_strip_bg: "#232530",
    tab_active_bg: "#44475a",
    accent: "#bd93f9",
    indicator: "#bd93f9",
    workspace_dot: "#bd93f9",
    attention: "#ffb86c",
    progress: "#50fa7b",
    border: "#44475a",
    divider: "#383a4a",
    divider_hover: "#6272a4",
    divider_active: "#bd93f9",
    focus: "#bd93f9",
    focus_ring: "#bd93f9",
    selection_bg: "#44475a",
    hover_overlay: "#2a2c3a",
    pressed_overlay: "#343746",
    drop_target: "#31465e",
    drop_target_border: "#8be9fd",
    danger: "#ff5555",
    warning: "#ffb86c",
    success: "#50fa7b",
    scrim: "#000000",
    shadow: "#000000",
    ansi: &DARK_ANSI,
};
