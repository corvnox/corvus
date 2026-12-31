// SPDX-License-Identifier: GPL-3.0-or-later

//! Case-insensitive sidebar filter matching and query sanitization.

use crate::model::sanitize::sanitize_text;

/// Maximum sidebar filter query characters.
pub const MAX_QUERY_CHARS: usize = 48;

/// Sanitizes a filter query, stripping controls and capping length.
#[must_use]
pub fn sanitize_query(input: &str) -> String {
    sanitize_text(input, MAX_QUERY_CHARS).unwrap_or_default()
}

/// Whether `text` matches the filter query (case-insensitive substring).
#[must_use]
pub fn matches_query(text: &str, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }
    let needle: String = query.chars().flat_map(char::to_lowercase).collect();
    let haystack: String = text.chars().flat_map(char::to_lowercase).collect();
    haystack.contains(&needle)
}
