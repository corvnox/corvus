// SPDX-License-Identifier: GPL-3.0-or-later

//! Command catalog, shortcut labels, localization and palette filtering.

use crate::i18n::{Language, text};
use crate::model::sidebar::matches_query;

use super::action::CommandAction;
use super::table::CATALOG;

/// One palette entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    /// Action dispatched on selection.
    pub action: CommandAction,
    /// Short display title.
    pub title: &'static str,
    /// Translation key for the title.
    pub title_key: &'static str,
    /// Default shortcut hint.
    pub shortcut: &'static str,
}

/// All palette commands in display order (English default).
#[must_use]
pub fn catalog() -> &'static [Command] {
    &CATALOG
}

/// Localized palette commands in display order.
#[must_use]
pub fn catalog_for(lang: Language) -> Vec<Command> {
    CATALOG
        .iter()
        .map(|command| Command {
            title: text(lang, command.title_key),
            ..*command
        })
        .collect()
}

/// Filters commands by title/action match on `query` (English).
#[must_use]
pub fn filter_commands(query: &str) -> Vec<Command> {
    filter_commands_for(query, Language::En)
}

/// Filters localized commands by title/action match on `query`.
#[must_use]
pub fn filter_commands_for(query: &str, lang: Language) -> Vec<Command> {
    catalog_for(lang)
        .into_iter()
        .filter(|command| {
            matches_query(command.title, query)
                || matches_query(&format!("{:?}", command.action), query)
        })
        .collect()
}
