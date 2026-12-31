// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal tab child row paint data.

use crate::model::ids::{TabId, WorkspaceId};
use crate::model::pane::PaneStatus;

/// One terminal tab row nested under a workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarTerminalRow {
    /// Owning workspace id.
    pub workspace: WorkspaceId,
    /// Stable terminal tab id.
    pub tab: TabId,
    /// Sanitized tab title.
    pub title: String,
    /// Optional `#rrggbb` accent.
    pub accent: Option<String>,
    /// Session kind label (`local` or `ssh`).
    pub kind: String,
    /// Profile name or short cwd.
    pub detail: String,
    /// Active pane status.
    pub status: PaneStatus,
    /// Whether this terminal requests attention.
    pub attention: bool,
    /// Optional progress percentage.
    pub progress: Option<u8>,
    /// Pinned state.
    pub pinned: bool,
    /// Whether this is the active terminal tab of the active workspace.
    pub active: bool,
    /// Pane count inside the tab.
    pub panes: usize,
}
