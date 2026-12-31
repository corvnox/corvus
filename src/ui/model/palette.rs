// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette paint data.

/// Command palette paint data.
pub struct PaletteView {
    /// Current filter query.
    pub query: String,
    /// Filtered titles with shortcut hints.
    pub items: Vec<(String, String)>,
    /// Selected row index.
    pub selected: usize,
}
