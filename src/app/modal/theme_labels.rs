// SPDX-License-Identifier: GPL-3.0-or-later

//! Human i18n labels for theme tokens, ANSI colors and options.

use crate::config::TOKEN_NAMES;
use crate::i18n::{Language, text};

/// Localized human label for a theme token index.
#[must_use]
pub fn token_label(lang: Language, index: usize) -> &'static str {
    let name = TOKEN_NAMES.get(index).copied().unwrap_or("");
    let key = format!("theme.token.{name}");
    let found = text(lang, &key);
    if found == "?" { name } else { found }
}

/// Localized human label for an ANSI color index (0..16).
#[must_use]
pub fn ansi_label(lang: Language, index: usize) -> String {
    let key = format!("theme.ansi.{index}");
    let found = text(lang, &key);
    if found == "?" {
        format!("ANSI {index}")
    } else {
        found.to_owned()
    }
}
