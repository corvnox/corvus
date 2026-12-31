// SPDX-License-Identifier: GPL-3.0-or-later

//! Reordering workspaces/terminal tabs and moving tabs between workspaces.

use crate::model::ids::{TabId, WorkspaceId};

use super::super::model::Workspace;

impl Workspace {
    /// Moves workspace `id` to `target` index (clamped).
    pub fn reorder_space(&mut self, id: WorkspaceId, target: usize) -> bool {
        let Some(index) = self.spaces.iter().position(|space| space.id == id) else {
            return false;
        };
        let dest = target.min(self.spaces.len().saturating_sub(1));
        if index == dest {
            return false;
        }
        let space = self.spaces.remove(index);
        self.spaces.insert(dest, space);
        true
    }

    /// Moves terminal `tab` to `target` index inside `space_id` (clamped).
    pub fn reorder_tab_in(&mut self, space_id: WorkspaceId, tab: TabId, target: usize) -> bool {
        let Some(space) = self.space_mut(space_id) else {
            return false;
        };
        let Some(index) = space.tabs.iter().position(|item| item.id == tab) else {
            return false;
        };
        let dest = target.min(space.tabs.len().saturating_sub(1));
        if index == dest {
            return false;
        }
        let moved = space.tabs.remove(index);
        space.tabs.insert(dest, moved);
        true
    }

    /// Moves terminal `tab` into `target_space` at `to_index` (end when None).
    pub fn move_tab(
        &mut self,
        tab: TabId,
        target_space: WorkspaceId,
        to_index: Option<usize>,
    ) -> bool {
        let Some(source_space) = self.space_of_tab(tab) else {
            return false;
        };
        if self.space(target_space).is_none() {
            return false;
        }
        if source_space == target_space {
            let last = self
                .space(target_space)
                .map_or(0, |space| space.tabs.len().saturating_sub(1));
            return self.reorder_tab_in(target_space, tab, to_index.unwrap_or(last));
        }
        let Some(source) = self.space_mut(source_space) else {
            return false;
        };
        let Some(index) = source.tabs.iter().position(|item| item.id == tab) else {
            return false;
        };
        let moved = source.tabs.remove(index);
        if source.active_tab == Some(tab) {
            source.active_tab = source
                .tabs
                .get(index.min(source.tabs.len().saturating_sub(1)))
                .or_else(|| source.tabs.last())
                .map(|item| item.id);
        }
        let Some(target) = self.space_mut(target_space) else {
            return false;
        };
        let insert_at = to_index.unwrap_or(target.tabs.len()).min(target.tabs.len());
        target.tabs.insert(insert_at, moved);
        target.active_tab = Some(tab);
        self.active_space = Some(target_space);
        true
    }
}
