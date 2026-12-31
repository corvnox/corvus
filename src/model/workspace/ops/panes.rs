// SPDX-License-Identifier: GPL-3.0-or-later

//! Splitting, closing and focusing panes inside tabs.

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::split::{Axis, SplitError};

use super::super::model::{MAX_PANES, Workspace};

impl Workspace {
    /// Splits a pane in a tab with a new pane and focuses it.
    pub fn split_pane(
        &mut self,
        tab: TabId,
        target: PaneId,
        axis: Axis,
        spec: PaneSpec,
        max_panes: usize,
    ) -> Result<PaneId, SplitError> {
        if self.pane_count() >= MAX_PANES {
            return Err(SplitError::PaneLimit);
        }
        let pane = self.allocate_pane();
        let some_tab = self.tab_mut(tab).ok_or(SplitError::PaneNotFound)?;
        let limit = max_panes.min(MAX_PANES);
        some_tab.split(target, axis, pane, limit)?;
        self.specs.insert(pane, spec);
        self.active_tab = Some(tab);
        Ok(pane)
    }

    /// Closes a pane; removes its tab when the pane was the last one.
    pub fn close_pane(&mut self, pane: PaneId) -> Option<TabId> {
        let tab_id = self.tab_of_pane(pane)?;
        let close_tab = self.tab(tab_id).is_some_and(|tab| tab.panes().len() <= 1);
        if close_tab {
            self.remove_tab(tab_id);
            return Some(tab_id);
        }
        if let Some(tab) = self.tab_mut(tab_id) {
            let _ = tab.close_pane(pane);
        }
        self.specs.remove(&pane);
        Some(tab_id)
    }

    /// Focuses a pane inside a tab and marks the tab active.
    pub fn focus_pane(&mut self, tab: TabId, pane: PaneId) -> bool {
        let Some(target) = self.tab_mut(tab) else {
            return false;
        };
        if !target.focus_pane(pane) {
            return false;
        }
        self.active_tab = Some(tab);
        true
    }

    /// Focuses the next/previous pane in the active tab.
    pub fn cycle_pane(&mut self, backwards: bool) {
        if let Some(id) = self.active_tab
            && let Some(tab) = self.tab_mut(id)
        {
            tab.focus_next_pane(backwards);
        }
    }

    /// Toggles zoom on the active pane.
    pub fn toggle_zoom(&mut self) {
        if let Some(id) = self.active_tab
            && let Some(tab) = self.tab_mut(id)
        {
            tab.zoomed = !tab.zoomed;
        }
    }
}
