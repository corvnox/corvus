// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace queries for tabs, panes and specs.

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::tab::Tab;

use super::model::Workspace;

impl Workspace {
    /// Finds a tab by id.
    #[must_use]
    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    /// Finds a mutable tab by id.
    #[must_use]
    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// Index of a tab in strip order.
    #[must_use]
    pub fn tab_index(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    /// Active tab reference when the workspace is non-empty.
    #[must_use]
    pub fn active(&self) -> Option<&Tab> {
        self.active_tab.and_then(|id| self.tab(id))
    }

    /// Active mutable tab reference.
    #[must_use]
    pub fn active_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active_tab?;
        self.tab_mut(id)
    }

    /// Finds the tab containing `pane`.
    #[must_use]
    pub fn tab_of_pane(&self, pane: PaneId) -> Option<TabId> {
        self.tabs
            .iter()
            .find(|tab| tab.tree.contains(pane))
            .map(|tab| tab.id)
    }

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

    /// Total panes across tabs.
    #[must_use]
    pub fn pane_count(&self) -> usize {
        self.tabs.iter().map(|tab| tab.panes().len()).sum()
    }

    /// Applies a rename or move action to the tab order, preserving active.
    pub fn reorder_tab(&mut self, tab: TabId, to_index: usize) {
        let Some(from) = self.tab_index(tab) else {
            return;
        };
        let tab = self.tabs.remove(from);
        let target = to_index.min(self.tabs.len());
        self.tabs.insert(target, tab);
    }
}
