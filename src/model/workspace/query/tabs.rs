// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace and terminal tab lookups.

use crate::model::ids::{TabId, WorkspaceId};
use crate::model::tab::Tab;

use super::super::model::Workspace;
use super::super::space::Space;

impl Workspace {
    /// Finds a workspace by id.
    #[must_use]
    pub fn space(&self, id: WorkspaceId) -> Option<&Space> {
        self.spaces.iter().find(|space| space.id == id)
    }

    /// Finds a mutable workspace by id.
    #[must_use]
    pub fn space_mut(&mut self, id: WorkspaceId) -> Option<&mut Space> {
        self.spaces.iter_mut().find(|space| space.id == id)
    }

    /// Active workspace reference when selected.
    #[must_use]
    pub fn active_space(&self) -> Option<&Space> {
        self.active_space.and_then(|id| self.space(id))
    }

    /// Active workspace mutable reference when selected.
    #[must_use]
    pub fn active_space_mut(&mut self) -> Option<&mut Space> {
        let id = self.active_space?;
        self.space_mut(id)
    }

    /// Terminal tabs of the active workspace.
    #[must_use]
    pub fn tabs(&self) -> &[Tab] {
        self.active_space()
            .map_or(&[], |space| space.tabs.as_slice())
    }

    /// Finds a terminal tab by id across workspaces.
    #[must_use]
    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.spaces
            .iter()
            .flat_map(|space| space.tabs.iter())
            .find(|tab| tab.id == id)
    }

    /// Finds a mutable terminal tab by id across workspaces.
    #[must_use]
    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.spaces
            .iter_mut()
            .flat_map(|space| space.tabs.iter_mut())
            .find(|tab| tab.id == id)
    }

    /// Index of a terminal tab in its workspace strip.
    #[must_use]
    pub fn tab_index(&self, id: TabId) -> Option<usize> {
        self.spaces
            .iter()
            .find_map(|space| space.tabs.iter().position(|tab| tab.id == id))
    }
}
