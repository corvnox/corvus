// SPDX-License-Identifier: GPL-3.0-or-later

//! Automatic pane/tab cleanup when a terminal process exits.

use crate::model::ids::PaneId;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Closes a pane whose terminal process exited automatically.
    ///
    /// Removes the pane and collapses its split so surviving panes take the
    /// full area; when it was the last pane, removes the tab without recording
    /// it in reopen history.
    pub(crate) fn auto_close_exited_pane(&mut self, pane: PaneId) {
        let Some(tab_id) = self.workspace.tab_of_pane(pane) else {
            return;
        };
        let last = self
            .workspace
            .tab(tab_id)
            .is_some_and(|tab| tab.panes().len() <= 1);
        self.forget_pane_state(pane);
        if last {
            let panes = self
                .workspace
                .tab(tab_id)
                .map(|tab| tab.panes())
                .unwrap_or_default();
            if !self.workspace.remove_tab(tab_id) {
                return;
            }
            for other in panes {
                self.forget_pane_state(other);
            }
            self.after_close();
        } else {
            self.workspace.close_pane(pane);
            self.dirty = true;
            self.persist();
        }
    }

    fn forget_pane_state(&mut self, pane: PaneId) {
        self.runtimes.remove(&pane);
        self.text.panes.remove(&pane);
        if self.text.selecting == Some(pane) {
            self.text.selecting = None;
        }
        if self.text.scrollbar.is_some_and(|(id, _)| id == pane) {
            self.text.scrollbar = None;
        }
        if self.text.last_click.is_some_and(|(_, id, _, _)| id == pane) {
            self.text.last_click = None;
        }
    }
}
