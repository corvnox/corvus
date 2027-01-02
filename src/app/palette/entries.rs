// SPDX-License-Identifier: GPL-3.0-or-later

//! One palette entry model before and after fuzzy ranking.

use crate::model::palette::PaletteAction;

/// One palette/quick-open row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteEntry {
    /// Stable identifier for recents.
    pub id: String,
    /// Localized title.
    pub title: String,
    /// Localized section/description or disabled reason.
    pub description: String,
    /// Configured shortcut hint.
    pub shortcut: String,
    /// Action invoked on selection.
    pub action: PaletteAction,
    /// Whether the entry can execute now.
    pub enabled: bool,
    /// Char indices in `title` matched by the fuzzy query.
    pub highlight: Vec<usize>,
}
