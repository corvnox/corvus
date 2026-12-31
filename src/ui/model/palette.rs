// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette paint data.

/// One rendered palette command row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteItem {
    /// Localized command title.
    pub title: String,
    /// Localized short group/description.
    pub description: String,
    /// Configured shortcut hint.
    pub shortcut: String,
}

/// Command palette paint data.
pub struct PaletteView {
    /// Current filter query.
    pub query: String,
    /// Filtered rows with title, description and shortcut.
    pub items: Vec<PaletteItem>,
    /// Selected row index.
    pub selected: usize,
}
