// SPDX-License-Identifier: GPL-3.0-or-later

//! Flattened sidebar tree row types.

use crate::model::ids::WorkspaceId;

use super::terminal_row::SidebarTerminalRow;
use super::workspace_row::SidebarWorkspaceRow;

/// Kind-specific data for one flattened sidebar row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarRowKind {
    /// Workspace parent row.
    Workspace(SidebarWorkspaceRow),
    /// Terminal tab child row.
    Terminal(SidebarTerminalRow),
    /// Empty workspace action row.
    Empty {
        /// Workspace that has no terminal tabs.
        workspace: WorkspaceId,
    },
}

/// One renderable row in the sidebar workspace tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarRow {
    /// Indentation depth (0 workspace, 1 child).
    pub depth: u8,
    /// Row kind and data.
    pub kind: SidebarRowKind,
    /// Whether a workspace row is effectively expanded.
    pub expanded: bool,
    /// Whether this row is active/selected.
    pub active: bool,
}
