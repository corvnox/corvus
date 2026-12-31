// SPDX-License-Identifier: GPL-3.0-or-later

//! Command catalog, shortcut labels and palette filtering.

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
    /// Default shortcut hint.
    pub shortcut: &'static str,
}

/// All palette commands in display order.
#[must_use]
pub fn catalog() -> &'static [Command] {
    &CATALOG
}

/// Filters commands by title/action match on `query`.
#[must_use]
pub fn filter_commands(query: &str) -> Vec<Command> {
    CATALOG
        .iter()
        .copied()
        .filter(|command| {
            matches_query(command.title, query)
                || matches_query(&format!("{:?}", command.action), query)
        })
        .collect()
}
