// SPDX-License-Identifier: GPL-3.0-or-later

//! Welcome / first-run overlay paint data.

/// One welcome quick-action or recent-folder row.
pub struct WelcomeRowView {
    /// Localized row title.
    pub label: String,
    /// Localized detail, path or shortcut.
    pub detail: String,
    /// Whether this row is selected.
    pub selected: bool,
}

/// Complete welcome overlay paint data.
pub struct WelcomeView {
    /// Panel title.
    pub title: String,
    /// Subtitle line.
    pub subtitle: String,
    /// Quick actions section heading.
    pub actions_title: String,
    /// Number of rows belonging to the actions section.
    pub actions_count: usize,
    /// Recent folders section heading.
    pub recents_title: String,
    /// Empty recent folders hint.
    pub no_recents: String,
    /// Selected row index.
    pub selected: usize,
    /// Action and recent rows.
    pub rows: Vec<WelcomeRowView>,
    /// Cheatsheet section heading.
    pub cheatsheet_title: String,
    /// Shortcut label/chord rows.
    pub cheatsheet: Vec<(String, String)>,
    /// Optional SSH helper missing guidance.
    pub ssh_missing: Option<String>,
    /// Keyboard hint line.
    pub hint: String,
}
