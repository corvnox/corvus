// SPDX-License-Identifier: GPL-3.0-or-later

//! Solarized preset token values.

use super::super::model::ThemeSpec;
use super::ansi::DARK_ANSI;

pub(crate) const SOLARIZED: ThemeSpec = ThemeSpec {
    background: "#002b36",
    ui_background: "#073642",
    pane_bg: "#002b36",
    modal_bg: "#073642",
    popup_bg: "#083947",
    foreground: "#93a1a1",
    ui_foreground: "#93a1a1",
    cursor: "#fdf6e3",
    tab_active_fg: "#fdf6e3",
    tab_inactive_fg: "#93a1a1",
    selection_fg: "#fdf6e3",
    disabled_fg: "#6f878d",
    sidebar_bg: "#062a34",
    sidebar_row_hover: "#0b3a48",
    sidebar_row_selected: "#0f4656",
    workspace_bar_bg: "#073642",
    terminal_strip_bg: "#073746",
    tab_active_bg: "#0a4b5a",
    accent: "#268bd2",
    indicator: "#268bd2",
    workspace_dot: "#268bd2",
    attention: "#b58900",
    progress: "#2aa198",
    border: "#586e75",
    divider: "#0a424f",
    divider_hover: "#7f959c",
    divider_active: "#268bd2",
    focus: "#268bd2",
    focus_ring: "#268bd2",
    selection_bg: "#586e75",
    hover_overlay: "#0b3a48",
    pressed_overlay: "#0f4656",
    drop_target: "#144b5a",
    drop_target_border: "#2aa198",
    danger: "#dc322f",
    warning: "#b58900",
    success: "#2aa198",
    scrim: "#000000",
    shadow: "#000000",
    ansi: &DARK_ANSI,
};
