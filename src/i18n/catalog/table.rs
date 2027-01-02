// SPDX-License-Identifier: GPL-3.0-or-later

//! Catalog group tables and lookup helpers.

use super::super::language::Language;
use super::{
    en_1, en_2, en_3, en_4, en_5, en_6, en_7, en_8, en_9, en_10, es_1, es_2, es_3, es_4, es_5,
    es_6, es_7, es_8, es_9, es_10, es_11,
};

const EN_GROUPS: &[&[(&str, &str)]] = &[
    en_1::TABLE,
    en_2::TABLE,
    en_3::TABLE,
    en_4::TABLE,
    en_5::TABLE,
    en_6::TABLE,
    en_7::TABLE,
    en_8::TABLE,
    en_9::TABLE,
    en_10::TABLE,
];
const ES_GROUPS: &[&[(&str, &str)]] = &[
    es_1::TABLE,
    es_2::TABLE,
    es_3::TABLE,
    es_4::TABLE,
    es_5::TABLE,
    es_6::TABLE,
    es_7::TABLE,
    es_8::TABLE,
    es_9::TABLE,
    es_10::TABLE,
    es_11::TABLE,
];

/// Finds a key in the language table, falling back to English.
pub(crate) fn find(lang: Language, key: &str) -> Option<&'static str> {
    let groups = match lang {
        Language::En => EN_GROUPS,
        Language::Es => ES_GROUPS,
    };
    for group in groups {
        if let Some((_, value)) = group.iter().find(|(name, _)| *name == key) {
            return Some(value);
        }
    }
    if lang != Language::En {
        return find(Language::En, key);
    }
    None
}

/// Iterates every catalog entry for `lang`.
#[cfg(test)]
pub(crate) fn entries(lang: Language) -> impl Iterator<Item = (&'static str, &'static str)> {
    let groups = match lang {
        Language::En => EN_GROUPS,
        Language::Es => ES_GROUPS,
    };
    groups.iter().flat_map(|group| group.iter().copied())
}
