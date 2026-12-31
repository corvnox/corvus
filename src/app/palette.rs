// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette filtering and selection state.

use crate::i18n::Language;
use crate::model::palette::{Command, CommandAction, filter_commands_for};
use crate::model::sidebar::MAX_QUERY_CHARS;

/// Open palette query and selected row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteState {
    /// Current filter query.
    pub query: String,
    /// Selected result index.
    pub selected: usize,
}

impl Default for PaletteState {
    fn default() -> Self {
        Self::new()
    }
}

impl PaletteState {
    /// Opens an empty palette query.
    #[must_use]
    pub fn new() -> Self {
        Self {
            query: String::new(),
            selected: 0,
        }
    }

    /// Filtered commands for the current query in `lang`.
    #[must_use]
    pub fn matches(&self, lang: Language) -> Vec<Command> {
        filter_commands_for(&self.query, lang)
    }

    /// Selected command action, if the list is non-empty.
    #[must_use]
    pub fn selected_action(&self, lang: Language) -> Option<CommandAction> {
        let matches = self.matches(lang);
        matches
            .get(self.selected.min(matches.len().saturating_sub(1)))
            .map(|command| command.action)
    }

    /// Appends a printable character and resets selection.
    pub fn push_char(&mut self, ch: char) {
        if !ch.is_control() && self.query.chars().count() < MAX_QUERY_CHARS {
            self.query.push(ch);
            self.selected = 0;
        }
    }

    /// Removes the last query character and resets selection.
    pub fn backspace(&mut self) {
        self.query.pop();
        self.selected = 0;
    }

    /// Moves the selection up/down within the filtered results.
    pub fn move_selection(&mut self, delta: i32, lang: Language) {
        let count = self.matches(lang).len();
        if count == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(count - 1) as i32;
        self.selected = ((current + delta).rem_euclid(count as i32)) as usize;
    }
}
