// SPDX-License-Identifier: GPL-3.0-or-later

//! Closing tabs and panes with runtime cleanup and tab fallback.

use crate::model::ids::{PaneId, TabId};

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Closes a tab and drops its pane runtimes.
    pub fn close_tab(&mut self, tab_id: TabId) {
        if let Some(tab) = crate::state::snapshot_tab(&self.workspace, tab_id) {
            let workspace = self.workspace.space_of_tab(tab_id);
            self.push_closed(crate::app::reopen::ClosedItem::Tab { workspace, tab });
        }
        let panes = self
            .workspace
            .tab(tab_id)
            .map(|tab| tab.panes())
            .unwrap_or_default();
        if !self.workspace.remove_tab(tab_id) {
            return;
        }
        for pane in panes {
            self.runtimes.remove(&pane);
        }
        self.after_close();
    }

    /// Closes a pane or its tab when it is the last pane.
    pub fn close_pane(&mut self, pane: PaneId) {
        let Some(tab_id) = self.workspace.tab_of_pane(pane) else {
            return;
        };
        let last = self
            .workspace
            .tab(tab_id)
            .is_some_and(|tab| tab.panes().len() <= 1);
        if last {
            self.close_tab(tab_id);
            return;
        }
        self.workspace.close_pane(pane);
        self.runtimes.remove(&pane);
        self.dirty = true;
        self.persist();
    }

    /// Closes the focused pane of the active tab.
    pub fn close_active_pane(&mut self) {
        if let Some(pane) = self.workspace.active().map(|tab| tab.active_pane) {
            self.close_pane(pane);
        }
    }

    /// Closes the active tab.
    pub fn close_active_tab(&mut self) {
        if let Some(tab) = self.workspace.active_tab_id() {
            self.close_tab(tab);
        }
    }

    pub(super) fn after_close(&mut self) {
        self.ensure_tab();
        self.dirty = true;
        self.persist();
    }
}
