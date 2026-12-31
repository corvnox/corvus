// SPDX-License-Identifier: GPL-3.0-or-later

//! Creating a split with a newly allocated pane placed before or after target.

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::split::{Axis, SplitError};

use super::super::model::{MAX_PANES, Workspace};

impl Workspace {
    /// Splits a pane with a newly allocated pane placed before/after it.
    pub fn split_pane_lead(
        &mut self,
        tab: TabId,
        target: PaneId,
        axis: Axis,
        spec: PaneSpec,
        max_panes: usize,
        new_first: bool,
    ) -> Result<PaneId, SplitError> {
        if self.pane_count() >= MAX_PANES {
            return Err(SplitError::PaneLimit);
        }
        let space_id = self.space_of_tab(tab).ok_or(SplitError::PaneNotFound)?;
        let pane = self.allocate_pane();
        let limit = max_panes.min(MAX_PANES);
        let target_tab = self.tab_mut(tab).ok_or(SplitError::PaneNotFound)?;
        target_tab.split_with(target, axis, pane, limit, new_first)?;
        self.specs.insert(pane, spec);
        self.active_space = Some(space_id);
        if let Some(space) = self.space_mut(space_id) {
            space.active_tab = Some(tab);
        }
        Ok(pane)
    }
}
