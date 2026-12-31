// SPDX-License-Identifier: GPL-3.0-or-later

//! Moving existing panes across terminal tabs as splits.

use crate::model::ids::{PaneId, TabId};
use crate::model::split::Axis;

use super::super::model::{MAX_PANES, Workspace};

impl Workspace {
    /// Moves an existing pane into a split of `target_tab` keeping its id/spec.
    #[allow(clippy::too_many_arguments)]
    pub fn move_pane_to_split(
        &mut self,
        source_tab: TabId,
        pane: PaneId,
        target_tab: TabId,
        target_pane: PaneId,
        axis: Axis,
        new_first: bool,
        max_panes: usize,
    ) -> bool {
        if source_tab == target_tab || !self.specs.contains_key(&pane) {
            return false;
        }
        let Some(source_space) = self.space_of_tab(source_tab) else {
            return false;
        };
        let Some(target_space) = self.space_of_tab(target_tab) else {
            return false;
        };
        let source_count = self.tab(source_tab).map_or(0, |tab| tab.panes().len());
        let target_count = self.tab(target_tab).map_or(0, |tab| tab.panes().len());
        let limit = max_panes.min(MAX_PANES);
        if source_count == 0
            || target_count == 0
            || target_count >= limit
            || !self
                .tab(source_tab)
                .is_some_and(|tab| tab.tree.contains(pane))
            || !self
                .tab(target_tab)
                .is_some_and(|tab| tab.tree.contains(target_pane))
        {
            return false;
        }
        let Some(target) = self.tab_mut(target_tab) else {
            return false;
        };
        if target
            .split_with(target_pane, axis, pane, limit, new_first)
            .is_err()
        {
            return false;
        }
        if source_count > 1 {
            if let Some(source) = self.tab_mut(source_tab) {
                let _ = source.close_pane(pane);
            }
        } else if let Some(space) = self.space_mut(source_space)
            && let Some(index) = space.tabs.iter().position(|item| item.id == source_tab)
        {
            space.tabs.remove(index);
            if space.active_tab == Some(source_tab) {
                space.active_tab = space
                    .tabs
                    .get(index.min(space.tabs.len().saturating_sub(1)))
                    .or_else(|| space.tabs.last())
                    .map(|item| item.id);
            }
        }
        if let Some(space) = self.space_mut(target_space) {
            space.active_tab = Some(target_tab);
        }
        self.active_space = Some(target_space);
        true
    }
}
