// SPDX-License-Identifier: GPL-3.0-or-later

//! Paper light preset token values.

use super::super::model::ThemeSpec;
use super::ansi::LIGHT_ANSI;

pub(crate) const PAPER: ThemeSpec = ThemeSpec {
    background: "#faf8f5",
    ui_background: "#f0ece6",
    pane_bg: "#faf8f5",
    modal_bg: "#ffffff",
    popup_bg: "#ffffff",
    foreground: "#2b2b2b",
    ui_foreground: "#2b2b2b",
    cursor: "#444444",
    tab_active_fg: "#1c1c1c",
    tab_inactive_fg: "#55504a",
    selection_fg: "#ffffff",
    disabled_fg: "#6a655f",
    sidebar_bg: "#e8e2da",
    sidebar_row_hover: "#ddd5cb",
    sidebar_row_selected: "#d2c9bd",
    workspace_bar_bg: "#f0ece6",
    terminal_strip_bg: "#ede8e1",
    tab_active_bg: "#ffffff",
    accent: "#2f5d7c",
    indicator: "#2f5d7c",
    workspace_dot: "#2f5d7c",
    attention: "#7a4b00",
    progress: "#1f6b32",
    border: "#b0a89c",
    divider: "#c8bfb2",
    divider_hover: "#7a7064",
    divider_active: "#2f5d7c",
    focus: "#2f5d7c",
    focus_ring: "#2f5d7c",
    selection_bg: "#2f5d7c",
    hover_overlay: "#e2dcd3",
    pressed_overlay: "#d5cdc1",
    drop_target: "#d8e8f4",
    drop_target_border: "#1f5f99",
    danger: "#b42318",
    warning: "#7a4b00",
    success: "#1f6b32",
    scrim: "#000000",
    shadow: "#000000",
    ansi: &LIGHT_ANSI,
};
