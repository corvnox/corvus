// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace tab bar paint view types.

use crate::model::ids::WorkspaceId;

/// One workspace entry shown in the top workspace bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceTabItem {
    /// Stable workspace id.
    pub workspace: WorkspaceId,
    /// Sanitized workspace title.
    pub title: String,
    /// Optional `#rrggbb` accent.
    pub accent: Option<String>,
    /// Whether this workspace is active.
    pub active: bool,
    /// Whether any terminal tab requests attention.
    pub attention: bool,
    /// Terminal tab count inside this workspace.
    pub terminals: usize,
    /// Pane count inside this workspace.
    pub panes: usize,
}

/// Workspace bar snapshot for one frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceTabsView {
    /// Workspaces in strip order.
    pub items: Vec<WorkspaceTabItem>,
    /// Active workspace id when any.
    pub active: Option<WorkspaceId>,
}
