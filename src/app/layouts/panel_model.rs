// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual layout manager overlay state.

/// Inline edit mode inside the layout manager.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutsEditKind {
    /// Save the active workspace layout under a new name.
    SaveNew,
    /// Rename a layout that previously had this name (same workspace).
    Rename(String),
}

/// Open layout manager state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutsPanelState {
    /// Selected saved layout index.
    pub selected: usize,
    /// Active inline name edit `(kind, buffer)`.
    pub edit: Option<(LayoutsEditKind, String)>,
}
