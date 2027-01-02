// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal text-layer, search and copy-mode translation keys.

pub const SEARCH_PLACEHOLDER: &str = "search.placeholder";
pub const SEARCH_PROMPT: &str = "search.prompt";
pub const SEARCH_NO_MATCHES: &str = "search.no_matches";
pub const SEARCH_STATUS: &str = "search.status";
pub const SEARCH_CASE: &str = "search.case";
pub const SEARCH_WORD: &str = "search.word";
pub const COPY_COPIED: &str = "copy.copied";
pub const COPY_EMPTY: &str = "copy.empty";
pub const COPY_MODE_TITLE: &str = "copy.mode_title";
pub const COPY_MODE_HINT: &str = "copy.mode_hint";

/// All keys in this module.
pub const ALL: &[&str] = &[
    SEARCH_PLACEHOLDER,
    SEARCH_PROMPT,
    SEARCH_NO_MATCHES,
    SEARCH_STATUS,
    SEARCH_CASE,
    SEARCH_WORD,
    COPY_COPIED,
    COPY_EMPTY,
    COPY_MODE_TITLE,
    COPY_MODE_HINT,
];
