// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager overlay paint data.

/// One saved layout row.
pub struct LayoutsRowView {
    /// Layout name.
    pub title: String,
    /// Workspace title/detail.
    pub detail: String,
    /// Preview summary (tabs/panes/ratios).
    pub preview: String,
    /// Whether this layout is marked default.
    pub default: bool,
    /// Whether this row is selected.
    pub selected: bool,
}

/// Complete layout manager paint data.
pub struct LayoutsView {
    /// Panel title.
    pub title: String,
    /// Saved layout rows.
    pub rows: Vec<LayoutsRowView>,
    /// Selected row index.
    pub selected: usize,
    /// Empty-list hint.
    pub empty: String,
    /// Inline name-edit buffer when editing.
    pub editing: Option<String>,
    /// Heading shown above the edit field.
    pub edit_label: String,
    /// Keyboard hint line.
    pub hint: String,
}
