// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette filtering and selection state.

use crate::model::palette::{Command, CommandAction, filter_commands};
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

    /// Filtered commands for the current query.
    #[must_use]
    pub fn matches(&self) -> Vec<Command> {
        filter_commands(&self.query)
    }

    /// Selected command action, if the list is non-empty.
    #[must_use]
    pub fn selected_action(&self) -> Option<CommandAction> {
        let matches = self.matches();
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
    pub fn move_selection(&mut self, delta: i32) {
        let count = self.matches().len();
        if count == 0 {
            self.selected = 0;
            return;
        }
        let current = self.selected.min(count - 1) as i32;
        self.selected = ((current + delta).rem_euclid(count as i32)) as usize;
    }
}
