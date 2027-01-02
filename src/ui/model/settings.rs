// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings panel and keymap editor paint data.

/// One settings/keymap row.
pub struct SettingsRowView {
    /// Optional localized section prefix.
    pub section: Option<String>,
    /// Localized row label.
    pub label: String,
    /// Current value, captured chord or inline edit buffer.
    pub value: String,
    /// Whether this row is selected.
    pub selected: bool,
}

/// Complete settings overlay paint data.
pub struct SettingsView {
    /// Panel title.
    pub title: String,
    /// General tab label.
    pub tab_general: String,
    /// Keymap tab label.
    pub tab_keys: String,
    /// Whether the general tab is active.
    pub general_active: bool,
    /// Whether the keymap tab is active.
    pub keys_active: bool,
    /// Filter query text.
    pub filter: String,
    /// Filter placeholder.
    pub filter_placeholder: String,
    /// Whether the filter field is focused.
    pub search_focused: bool,
    /// Visible rows.
    pub rows: Vec<SettingsRowView>,
    /// Selected row index.
    pub selected: usize,
    /// Inline validation error.
    pub error: Option<String>,
    /// Contextual keyboard hint line.
    pub hint: String,
    /// Save button label.
    pub save_label: String,
    /// Revert button label.
    pub revert_label: String,
    /// Reset button label.
    pub reset_label: String,
}
