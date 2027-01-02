// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached sessions overlay paint data.

/// One daemon session row.
pub struct DetachedRowView {
    /// Row label (pane id + geometry).
    pub label: String,
    /// Status detail (alive/exited + buffered bytes).
    pub detail: String,
    /// Whether this row is selected.
    pub selected: bool,
}

/// Complete detached sessions paint data.
pub struct DetachedView {
    /// Panel title.
    pub title: String,
    /// Session rows.
    pub rows: Vec<DetachedRowView>,
    /// Selected row index.
    pub selected: usize,
    /// Empty-list message.
    pub empty: String,
    /// Keyboard hint line.
    pub hint: String,
}
