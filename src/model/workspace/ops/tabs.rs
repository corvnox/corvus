// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening, closing and cycling top-level tabs.

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;

use super::super::model::{MAX_PANES, MAX_TABS, Workspace};

impl Workspace {
    /// Opens a new tab with a single terminal pane and focuses it.
    pub fn add_tab(
        &mut self,
        spec: PaneSpec,
        title: &str,
        accent: Option<String>,
    ) -> Option<(TabId, PaneId)> {
        if self.tabs.len() >= MAX_TABS || self.pane_count() >= MAX_PANES {
            return None;
        }
        let tab_id = self.allocate_tab();
        let pane = self.allocate_pane();
        self.specs.insert(pane, spec);
        self.tabs
            .push(crate::model::tab::Tab::new(tab_id, pane, title, accent));
        self.active_tab = Some(tab_id);
        Some((tab_id, pane))
    }

    /// Removes a tab and its pane specs, fixing active selection.
    pub fn remove_tab(&mut self, tab: TabId) -> bool {
        let Some(index) = self.tab_index(tab) else {
            return false;
        };
        let removed = self.tabs.remove(index);
        for pane in removed.panes() {
            self.specs.remove(&pane);
        }
        if self.active_tab == Some(tab) {
            let next = self
                .tabs
                .get(index.min(self.tabs.len().saturating_sub(1)))
                .or_else(|| self.tabs.last())
                .map(|tab| tab.id);
            self.active_tab = next;
        }
        true
    }

    /// Focuses a tab.
    pub fn focus_tab(&mut self, tab: TabId) -> bool {
        if self.tab(tab).is_none() {
            return false;
        }
        self.active_tab = Some(tab);
        if let Some(current) = self.tab_mut(tab) {
            current.attention = false;
        }
        true
    }

    /// Cycles focus across tabs with optional wrap.
    pub fn cycle_tab(&mut self, backwards: bool) {
        if self.tabs.len() < 2 {
            return;
        }
        let index = self
            .active_tab
            .and_then(|id| self.tab_index(id))
            .unwrap_or(0);
        let len = self.tabs.len();
        let next = if backwards {
            (index + len - 1) % len
        } else {
            (index + 1) % len
        };
        let id = self.tabs[next].id;
        self.focus_tab(id);
    }
}
