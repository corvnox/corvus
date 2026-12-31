// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane spec lookups, counts and terminal tab reordering.

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;

use super::super::model::Workspace;
use super::super::space::Space;

impl Workspace {
    /// Pane specification lookup.
    #[must_use]
    pub fn spec(&self, pane: PaneId) -> Option<&PaneSpec> {
        self.specs.get(&pane)
    }

    /// Mutable pane specification lookup.
    #[must_use]
    pub fn spec_mut(&mut self, pane: PaneId) -> Option<&mut PaneSpec> {
        self.specs.get_mut(&pane)
    }

    /// Total panes across all workspaces and tabs.
    #[must_use]
    pub fn pane_count(&self) -> usize {
        self.spaces.iter().map(Space::pane_count).sum()
    }

    /// Total terminal tabs across all workspaces.
    #[must_use]
    pub fn tab_count(&self) -> usize {
        self.spaces.iter().map(|space| space.tabs.len()).sum()
    }

    /// All pane ids across workspaces in deterministic order.
    #[must_use]
    pub fn all_panes(&self) -> Vec<PaneId> {
        self.spaces
            .iter()
            .flat_map(|space| space.tabs.iter())
            .flat_map(crate::model::tab::Tab::panes)
            .collect()
    }

    /// Reorders a terminal tab within its workspace.
    pub fn reorder_tab(&mut self, tab: TabId, to_index: usize) {
        let Some(space_id) = self.space_of_tab(tab) else {
            return;
        };
        let Some(space) = self.space_mut(space_id) else {
            return;
        };
        let Some(from) = space.tabs.iter().position(|item| item.id == tab) else {
            return;
        };
        let moved = space.tabs.remove(from);
        let target = to_index.min(space.tabs.len());
        space.tabs.insert(target, moved);
    }
}
