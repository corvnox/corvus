// SPDX-License-Identifier: GPL-3.0-or-later

//! Concrete hex token values for built-in presets.

use super::model::ThemeSpec;

pub(super) const BERLIN: ThemeSpec = ThemeSpec {
    background: "#000000",
    foreground: "#cccccc",
    cursor: "#ffffff",
    ui_background: "#0a0a0a",
    ui_foreground: "#cccccc",
    sidebar_bg: "#0e0e0e",
    border: "#333333",
    divider: "#262626",
    focus: "#ffffff",
    accent: "#e6e6e6",
    tab_active_bg: "#1c1c1c",
    tab_active_fg: "#ffffff",
    tab_inactive_fg: "#8a8a8a",
    selection_bg: "#333333",
    selection_fg: "#ffffff",
};

pub(super) const LONDON: ThemeSpec = ThemeSpec {
    background: "#ffffff",
    foreground: "#333333",
    cursor: "#555555",
    ui_background: "#f2f2f2",
    ui_foreground: "#333333",
    sidebar_bg: "#e9e9e9",
    border: "#aaaaaa",
    divider: "#c8c8c8",
    focus: "#333333",
    accent: "#555555",
    tab_active_bg: "#ffffff",
    tab_active_fg: "#222222",
    tab_inactive_fg: "#777777",
    selection_bg: "#555555",
    selection_fg: "#ffffff",
};

pub(super) const DRACULA: ThemeSpec = ThemeSpec {
    background: "#282a36",
    foreground: "#f8f8f2",
    cursor: "#f8f8f2",
    ui_background: "#21222c",
    ui_foreground: "#f8f8f2",
    sidebar_bg: "#1e1f29",
    border: "#44475a",
    divider: "#383a4a",
    focus: "#bd93f9",
    accent: "#bd93f9",
    tab_active_bg: "#44475a",
    tab_active_fg: "#ffffff",
    tab_inactive_fg: "#8d90a4",
    selection_bg: "#44475a",
    selection_fg: "#f8f8f2",
};

pub(super) const SOLARIZED: ThemeSpec = ThemeSpec {
    background: "#002b36",
    foreground: "#839496",
    cursor: "#93a1a1",
    ui_background: "#073642",
    ui_foreground: "#93a1a1",
    sidebar_bg: "#062a34",
    border: "#586e75",
    divider: "#0a424f",
    focus: "#268bd2",
    accent: "#268bd2",
    tab_active_bg: "#0a4b5a",
    tab_active_fg: "#fdf6e3",
    tab_inactive_fg: "#708b91",
    selection_bg: "#586e75",
    selection_fg: "#fdf6e3",
};
