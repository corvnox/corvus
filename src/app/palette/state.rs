// SPDX-License-Identifier: GPL-3.0-or-later

//! Palette query, selection and mode state.

use crate::model::sidebar::MAX_QUERY_CHARS;

/// Which palette surface is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaletteKind {
    /// Command palette (`Ctrl+Shift+P`).
    #[default]
    Commands,
    /// Global quick-open (`Ctrl+P`).
    QuickOpen,
    /// New terminal launcher and file picker.
    Launcher,
}

/// Open palette query, selected row and mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteState {
    /// Current filter query.
    pub query: String,
    /// Selected result index.
    pub selected: usize,
    /// Palette surface mode.
    pub kind: PaletteKind,
}

impl Default for PaletteState {
    fn default() -> Self {
        Self::new()
    }
}

impl PaletteState {
    /// Opens an empty command palette query.
    #[must_use]
    pub fn new() -> Self {
        Self {
            query: String::new(),
            selected: 0,
            kind: PaletteKind::Commands,
        }
    }

    /// Opens an empty quick-open query.
    #[must_use]
    pub fn quick_open() -> Self {
        Self {
            query: String::new(),
            selected: 0,
            kind: PaletteKind::QuickOpen,
        }
    }

    /// Opens an empty launcher query.
    #[must_use]
    pub fn launcher() -> Self {
        Self {
            query: String::new(),
            selected: 0,
            kind: PaletteKind::Launcher,
        }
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
}
