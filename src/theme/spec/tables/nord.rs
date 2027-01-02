// SPDX-License-Identifier: GPL-3.0-or-later

//! Nord preset token values.

use super::super::model::ThemeSpec;
use super::ansi::DARK_ANSI;

pub(crate) const NORD: ThemeSpec = ThemeSpec {
    background: "#2e3440",
    ui_background: "#292e39",
    pane_bg: "#2e3440",
    modal_bg: "#292e39",
    popup_bg: "#343b49",
    foreground: "#eceff4",
    ui_foreground: "#eceff4",
    cursor: "#d8dee9",
    tab_active_fg: "#ffffff",
    tab_inactive_fg: "#c0c8d8",
    selection_fg: "#ffffff",
    disabled_fg: "#8f98a8",
    sidebar_bg: "#2b303b",
    sidebar_row_hover: "#353c4a",
    sidebar_row_selected: "#3b4252",
    workspace_bar_bg: "#292e39",
    terminal_strip_bg: "#2a303c",
    tab_active_bg: "#3b4252",
    accent: "#88c0d0",
    indicator: "#88c0d0",
    workspace_dot: "#88c0d0",
    attention: "#ebcb8b",
    progress: "#a3be8c",
    border: "#434c5e",
    divider: "#3b4252",
    divider_hover: "#93a4bc",
    divider_active: "#88c0d0",
    focus: "#88c0d0",
    focus_ring: "#88c0d0",
    selection_bg: "#4c566a",
    hover_overlay: "#353c4a",
    pressed_overlay: "#3b4252",
    drop_target: "#2c4a5a",
    drop_target_border: "#88c0d0",
    danger: "#ff7b7b",
    warning: "#ebcb8b",
    success: "#a3be8c",
    scrim: "#000000",
    shadow: "#000000",
    ansi: &DARK_ANSI,
};
