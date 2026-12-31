// SPDX-License-Identifier: GPL-3.0-or-later

//! Effective theme token value lookup by index.

use super::super::model::ThemeConfig;
use super::names::TOKEN_NAMES;

/// Effective token value (override or preset) for theme panel editing.
pub fn token_value(theme: &ThemeConfig, index: usize) -> String {
    let spec = theme.preset.spec();
    let name = TOKEN_NAMES.get(index).copied().unwrap_or("");
    let over = theme
        .token_overrides()
        .into_iter()
        .find(|(n, _)| *n == name);
    match over.and_then(|(_, value)| value) {
        Some(value) => value.to_owned(),
        None => match name {
            "background" => spec.background.to_owned(),
            "ui_background" => spec.ui_background.to_owned(),
            "pane_bg" => spec.pane_bg.to_owned(),
            "modal_bg" => spec.modal_bg.to_owned(),
            "popup_bg" => spec.popup_bg.to_owned(),
            "foreground" => spec.foreground.to_owned(),
            "ui_foreground" => spec.ui_foreground.to_owned(),
            "cursor" => spec.cursor.to_owned(),
            "tab_active_fg" => spec.tab_active_fg.to_owned(),
            "tab_inactive_fg" => spec.tab_inactive_fg.to_owned(),
            "selection_fg" => spec.selection_fg.to_owned(),
            "disabled_fg" => spec.disabled_fg.to_owned(),
            "sidebar_bg" => spec.sidebar_bg.to_owned(),
            "sidebar_row_hover" => spec.sidebar_row_hover.to_owned(),
            "sidebar_row_selected" => spec.sidebar_row_selected.to_owned(),
            "workspace_bar_bg" => spec.workspace_bar_bg.to_owned(),
            "terminal_strip_bg" => spec.terminal_strip_bg.to_owned(),
            "tab_active_bg" => spec.tab_active_bg.to_owned(),
            "accent" => spec.accent.to_owned(),
            "indicator" => spec.indicator.to_owned(),
            "workspace_dot" => spec.workspace_dot.to_owned(),
            "attention" => spec.attention.to_owned(),
            "progress" => spec.progress.to_owned(),
            "border" => spec.border.to_owned(),
            "divider" => spec.divider.to_owned(),
            "divider_hover" => spec.divider_hover.to_owned(),
            "divider_active" => spec.divider_active.to_owned(),
            "focus" => spec.focus.to_owned(),
            "focus_ring" => spec.focus_ring.to_owned(),
            "selection_bg" => spec.selection_bg.to_owned(),
            "hover_overlay" => spec.hover_overlay.to_owned(),
            "pressed_overlay" => spec.pressed_overlay.to_owned(),
            "drop_target" => spec.drop_target.to_owned(),
            "drop_target_border" => spec.drop_target_border.to_owned(),
            "danger" => spec.danger.to_owned(),
            "warning" => spec.warning.to_owned(),
            "success" => spec.success.to_owned(),
            "scrim" => spec.scrim.to_owned(),
            "shadow" => spec.shadow.to_owned(),
            _ => String::new(),
        },
    }
}
