// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening, closing and cycling terminal tabs inside workspaces.

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;

use super::super::model::{MAX_PANES, MAX_TABS, Workspace};

impl Workspace {
    /// Opens a terminal tab in the active workspace and focuses it.
    pub fn add_tab(
        &mut self,
        spec: PaneSpec,
        title: &str,
        accent: Option<String>,
    ) -> Option<(TabId, PaneId)> {
        if self.tab_count() >= MAX_TABS || self.pane_count() >= MAX_PANES {
            return None;
        }
        let space_id = self.ensure_space();
        let tab_id = self.allocate_tab();
        let pane = self.allocate_pane();
        self.specs.insert(pane, spec);
        let space = self.space_mut(space_id)?;
        space
            .tabs
            .push(crate::model::tab::Tab::new(tab_id, pane, title, accent));
        space.active_tab = Some(tab_id);
        self.active_space = Some(space_id);
        Some((tab_id, pane))
    }

    /// Removes a terminal tab, keeping its workspace visible even when empty.
    pub fn remove_tab(&mut self, tab: TabId) -> bool {
        let Some(space_id) = self.space_of_tab(tab) else {
            return false;
        };
        let Some(space) = self.space_mut(space_id) else {
            return false;
        };
        let Some(index) = space.tabs.iter().position(|item| item.id == tab) else {
            return false;
        };
        let removed = space.tabs.remove(index);
        let panes = removed.panes();
        if space.active_tab == Some(tab) {
            space.active_tab = space
                .tabs
                .get(index.min(space.tabs.len().saturating_sub(1)))
                .or_else(|| space.tabs.last())
                .map(|item| item.id);
        }
        for pane in panes {
            self.specs.remove(&pane);
        }
        true
    }

    /// Focuses a terminal tab and its owning workspace.
    pub fn focus_tab(&mut self, tab: TabId) -> bool {
        let Some(space_id) = self.space_of_tab(tab) else {
            return false;
        };
        self.active_space = Some(space_id);
        let Some(space) = self.space_mut(space_id) else {
            return false;
        };
        space.active_tab = Some(tab);
        if let Some(current) = space.active_mut() {
            current.attention = false;
        }
        true
    }
}
