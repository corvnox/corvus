// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel paint view with localized groups, numerics and contrast.

use crate::config::TOKEN_NAMES;
use crate::i18n::{Language, format, keys, text};
use crate::theme::{ResolvedTheme, ThemePreset, contrast_ratio};
use crate::ui::model::{THEME_GROUPS, ThemeView};

use super::edit::{NUMERIC_COUNT, numeric_labels, numeric_value, theme_token_value};
use super::state::ThemeModalState;

/// Builds the theme panel paint view with live resolved token values.
#[must_use]
pub fn theme_view(state: &ThemeModalState, lang: Language) -> ThemeView {
    let presets = ThemePreset::ALL
        .iter()
        .map(|preset| (*preset, *preset == state.working.preset))
        .collect();
    let tokens = TOKEN_NAMES
        .iter()
        .enumerate()
        .map(|(index, label)| {
            (
                (*label).to_owned(),
                theme_token_value(&state.working, index),
            )
        })
        .collect();
    let labels = numeric_labels(lang);
    let numeric = (0..NUMERIC_COUNT)
        .map(|index| {
            (
                labels[index].to_owned(),
                numeric_value(&state.working, index),
            )
        })
        .collect();
    let groups = THEME_GROUPS
        .iter()
        .map(|(key, _, _)| text(lang, key))
        .collect();
    let theme = ResolvedTheme::resolve(&state.working);
    let text_ratio = contrast_ratio(theme.ui_foreground, theme.sidebar_bg);
    let indicator_ratio = contrast_ratio(theme.accent, theme.sidebar_bg);
    let contrast = vec![
        (
            format(
                lang,
                keys::layout::THEME_CONTRAST_TEXT,
                &[("ratio", &format!("{text_ratio:.1}:1"))],
            ),
            format!("{text_ratio:.1}:1"),
            text_ratio >= 4.5,
        ),
        (
            format(
                lang,
                keys::layout::THEME_CONTRAST_INDICATOR,
                &[("ratio", &format!("{indicator_ratio:.1}:1"))],
            ),
            format!("{indicator_ratio:.1}:1"),
            indicator_ratio >= 3.0,
        ),
    ];
    ThemeView {
        presets,
        selected: state.working.preset,
        groups,
        tokens,
        numeric,
        collapsed: state.collapsed.to_vec(),
        focus: state.focus,
        numeric_focus: state.numeric_focus,
        scroll: state.scroll,
        contrast,
        error: state.error.clone(),
    }
}
