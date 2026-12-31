// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar paint input types.

use crate::model::ids::{PaneId, TabId};
use crate::model::profile::ShellProfile;
use crate::model::sidebar::SidebarModel;
use crate::ssh::SshCollection;

/// Sidebar paint input.
pub struct SidebarView {
    /// Sidebar model (favorites/recent/query/collapsed/visibility).
    pub model: SidebarModel,
    /// SSH collection views and diagnostics.
    pub ssh: SshCollection,
    /// Configured local profiles.
    pub profiles: Vec<ShellProfile>,
    /// Open session rows.
    pub sessions: Vec<SessionRow>,
    /// Whether the search field has keyboard focus.
    pub search_focused: bool,
    /// Whether SSH UI should be visible.
    pub ssh_visible: bool,
}

/// One open session row in the sidebar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRow {
    /// Owning tab.
    pub tab: TabId,
    /// Pane id.
    pub pane: PaneId,
    /// Sanitized label.
    pub label: String,
    /// Short cwd/status detail.
    pub detail: String,
    /// Whether this row is the focused pane.
    pub active: bool,
}
