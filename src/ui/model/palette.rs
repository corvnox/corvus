// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette and quick-open paint data.

/// One rendered palette row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteItem {
    /// Localized entry title.
    pub title: String,
    /// Localized section/description or disabled reason.
    pub description: String,
    /// Configured shortcut hint.
    pub shortcut: String,
    /// Char indices in `title` matched by the fuzzy query.
    pub highlight: Vec<usize>,
    /// Whether the entry can execute currently.
    pub enabled: bool,
}

/// Command palette paint data.
pub struct PaletteView {
    /// Current filter query.
    pub query: String,
    /// Localized placeholder for the search field.
    pub placeholder: String,
    /// Localized empty-results message.
    pub no_results: String,
    /// Filtered rows with title, description and shortcut.
    pub items: Vec<PaletteItem>,
    /// Selected row index.
    pub selected: usize,
}
