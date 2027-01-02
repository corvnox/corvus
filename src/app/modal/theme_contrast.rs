// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline text, indicator and ANSI contrast lines for the theme panel.

use crate::i18n::keys::theme_panel::options as panel_keys;
use crate::i18n::{Language, format, keys};
use crate::theme::{ResolvedTheme, contrast_ratio};

pub(super) fn lines(lang: Language, theme: &ResolvedTheme) -> Vec<(String, String, bool)> {
    let text_ratio = contrast_ratio(theme.ui_foreground, theme.sidebar_bg);
    let indicator_ratio = contrast_ratio(theme.accent, theme.sidebar_bg);
    let ansi_ratio = theme
        .ansi
        .iter()
        .map(|color| contrast_ratio(*color, theme.background))
        .fold(f64::INFINITY, f64::min);
    let row = |key: &str, ratio: f64, ok: bool| {
        (
            format(lang, key, &[("ratio", &format!("{ratio:.1}:1"))]),
            format!("{ratio:.1}:1"),
            ok,
        )
    };
    vec![
        row(
            keys::layout::THEME_CONTRAST_TEXT,
            text_ratio,
            text_ratio >= 4.5,
        ),
        row(
            keys::layout::THEME_CONTRAST_INDICATOR,
            indicator_ratio,
            indicator_ratio >= 3.0,
        ),
        row(
            panel_keys::THEME_CONTRAST_ANSI,
            ansi_ratio,
            ansi_ratio >= 3.0,
        ),
    ]
}
