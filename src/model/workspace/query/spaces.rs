// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace ownership and active selection queries.

use crate::model::ids::{PaneId, TabId, WorkspaceId};
use crate::model::tab::Tab;

use super::super::model::Workspace;
use super::super::space::Space;

impl Workspace {
    /// Workspace owning a terminal tab.
    #[must_use]
    pub fn space_of_tab(&self, id: TabId) -> Option<WorkspaceId> {
        self.spaces
            .iter()
            .find(|space| space.tabs.iter().any(|tab| tab.id == id))
            .map(|space| space.id)
    }

    /// Workspace owning a pane.
    #[must_use]
    pub fn space_of_pane(&self, pane: PaneId) -> Option<WorkspaceId> {
        self.spaces
            .iter()
            .find(|space| space.tabs.iter().any(|tab| tab.tree.contains(pane)))
            .map(|space| space.id)
    }

    /// Active terminal tab reference in the active workspace.
    #[must_use]
    pub fn active(&self) -> Option<&Tab> {
        self.active_space().and_then(Space::active)
    }

    /// Active terminal tab mutable reference.
    #[must_use]
    pub fn active_mut(&mut self) -> Option<&mut Tab> {
        self.active_space_mut().and_then(Space::active_mut)
    }

    /// Active terminal tab identifier.
    #[must_use]
    pub fn active_tab_id(&self) -> Option<TabId> {
        self.active().map(|tab| tab.id)
    }

    /// Finds the terminal tab containing `pane` across workspaces.
    #[must_use]
    pub fn tab_of_pane(&self, pane: PaneId) -> Option<TabId> {
        self.spaces
            .iter()
            .flat_map(|space| space.tabs.iter())
            .find(|tab| tab.tree.contains(pane))
            .map(|tab| tab.id)
    }
}
