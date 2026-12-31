// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace parent row paint data.

use crate::model::ids::WorkspaceId;

/// One workspace parent row in the sidebar tree.
#[derive(Clone, Debug, PartialEq)]
pub struct SidebarWorkspaceRow {
    /// Stable workspace id.
    pub workspace: WorkspaceId,
    /// Sanitized workspace title.
    pub title: String,
    /// Optional `#rrggbb` accent.
    pub accent: Option<String>,
    /// Whether this workspace is active.
    pub active: bool,
    /// Effective expansion state (search may auto-expand).
    pub expanded: bool,
    /// Whether any terminal requests attention.
    pub attention: bool,
    /// Aggregate progress percentage when any.
    pub progress: Option<u8>,
    /// Animated chevron phase (0 collapsed..1 expanded).
    pub chevron_phase: f32,
    /// Terminal tab count.
    pub terminals: usize,
    /// Pane count across terminals.
    pub panes: usize,
}
