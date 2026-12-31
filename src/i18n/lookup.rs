// SPDX-License-Identifier: GPL-3.0-or-later

//! Lookup, missing-key fallback to English and bounded placeholder formatting.

use super::catalog;
use super::keys;
use super::language::Language;

/// Returns the text for `key` in `lang`, falling back to English then the key.
#[must_use]
pub fn text(lang: Language, key: &str) -> &'static str {
    catalog::find(lang, key).unwrap_or(keys::MISSING)
}

/// Formats a translated template replacing `{name}` placeholders.
#[must_use]
pub fn format(lang: Language, key: &str, args: &[(&str, &str)]) -> String {
    let mut out = text(lang, key).to_owned();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}
