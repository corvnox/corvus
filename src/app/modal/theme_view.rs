// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel paint view with human labels, ANSI, options and contrast.

use crate::app::modal::{
    ANSI_COUNT, ANSI_START, NUMERIC_COUNT, OPTION_START, TOKEN_COUNT, ansi_label, color_choices,
    numeric_labels, numeric_value, option_label, option_value, theme_token_value, token_label,
};
use crate::i18n::keys::theme_panel::options as panel_keys;
use crate::i18n::{Language, text};
use crate::platform::SystemAppearance;
use crate::theme::{ResolvedTheme, ThemePreset, effective_preset};
use crate::ui::model::{THEME_GROUPS, ThemeView};

use super::state::ThemeModalState;
use super::theme_contrast;

/// Builds the theme panel paint view with live resolved token values.
#[must_use]
pub fn theme_view(
    state: &ThemeModalState,
    lang: Language,
    appearance: SystemAppearance,
) -> ThemeView {
    let working = &state.working;
    let selected = effective_preset(working, appearance);
    let presets = ThemePreset::ALL
        .iter()
        .map(|preset| (*preset, *preset == selected))
        .collect();
    let tokens = (0..TOKEN_COUNT)
        .map(|index| {
            (
                token_label(lang, index).to_owned(),
                theme_token_value(working, index),
            )
        })
        .collect();
    let ansi = (0..ANSI_COUNT)
        .map(|index| (ansi_label(lang, index), working.ansi_value(index)))
        .collect();
    let options = (0..5)
        .map(|index| {
            (
                option_label(lang, index).to_owned(),
                option_value(lang, working, index),
            )
        })
        .collect();
    let labels = numeric_labels(lang);
    let numeric = (0..NUMERIC_COUNT)
        .map(|index| (labels[index].to_owned(), numeric_value(working, index)))
        .collect();
    let groups = THEME_GROUPS
        .iter()
        .map(|(key, _, _)| text(lang, key))
        .collect();
    let theme = ResolvedTheme::resolve_with_appearance(working, appearance);
    let contrast = theme_contrast::lines(lang, &theme);
    let ansi_focus = state
        .focus
        .filter(|index| (ANSI_START..OPTION_START).contains(index))
        .map(|index| index - ANSI_START);
    let option_focus = state
        .focus
        .filter(|index| *index >= OPTION_START)
        .map(|index| index - OPTION_START);
    let palette_focus = state
        .focus
        .is_some_and(|index| index < TOKEN_COUNT || (ANSI_START..OPTION_START).contains(&index));
    ThemeView {
        presets,
        selected,
        groups,
        tokens,
        numeric,
        collapsed: state.collapsed.to_vec(),
        focus: state.focus,
        numeric_focus: state.numeric_focus,
        scroll: state.scroll,
        contrast,
        ansi,
        options,
        ansi_focus,
        option_focus,
        ansi_title: text(lang, panel_keys::THEME_ANSI_TITLE).to_owned(),
        options_title: text(lang, panel_keys::THEME_OPTIONS_TITLE).to_owned(),
        palette_colors: color_choices(),
        palette_focus,
        error: state.error.clone(),
    }
}
