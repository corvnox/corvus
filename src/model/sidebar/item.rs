// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar item identities shared by hit testing and context menus.

use crate::model::ids::{PaneId, TabId, WorkspaceId};

/// A clickable sidebar row entry.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SidebarItem {
    /// Workspace row.
    Workspace(WorkspaceId),
    /// Chevron toggle for a workspace row.
    WorkspaceToggle(WorkspaceId),
    /// Empty-workspace action row that opens a new terminal.
    WorkspaceNewTerminal(WorkspaceId),
    /// Terminal tab row nested under a workspace.
    Terminal {
        /// Owning workspace.
        workspace: WorkspaceId,
        /// Terminal tab identifier.
        tab: TabId,
    },
    /// Favorite folder at index.
    Favorite(usize),
    /// SSH profile by name.
    Ssh(String),
    /// Local shell profile at index.
    Profile(usize),
    /// Recent folder at index.
    Recent(usize),
    /// Open terminal session by pane id.
    Session(PaneId),
}

impl SidebarItem {
    /// Stable key for selection/filter comparisons.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Workspace(id) => format!("workspace:{}", id.get()),
            Self::WorkspaceToggle(id) => format!("workspace-toggle:{}", id.get()),
            Self::WorkspaceNewTerminal(id) => format!("workspace-new:{}", id.get()),
            Self::Terminal { workspace, tab } => {
                format!("terminal:{}:{}", workspace.get(), tab.get())
            }
            Self::Favorite(index) => format!("fav:{index}"),
            Self::Ssh(name) => format!("ssh:{name}"),
            Self::Profile(index) => format!("profile:{index}"),
            Self::Recent(index) => format!("recent:{index}"),
            Self::Session(pane) => format!("session:{}", pane.get()),
        }
    }
}
