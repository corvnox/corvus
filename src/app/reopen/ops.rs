// SPDX-License-Identifier: GPL-3.0-or-later

//! Reopening recently closed tabs and workspaces from bounded snapshots.

use crate::app::state::CorvusApp;
use crate::state::{self, decode_layout_tabs};

use super::model::ClosedItem;

const MAX_CLOSED: usize = 8;

impl CorvusApp {
    /// Records a closed tab/workspace snapshot (bounded, no secrets).
    pub(crate) fn push_closed(&mut self, item: ClosedItem) {
        self.closed_items.push(item);
        if self.closed_items.len() > MAX_CLOSED {
            self.closed_items.remove(0);
        }
    }

    /// Reopens the most recently closed tab or workspace.
    pub fn reopen_closed(&mut self) -> bool {
        let Some(item) = self.closed_items.pop() else {
            return false;
        };
        let ok = match item {
            ClosedItem::Tab { workspace, tab } => self.reopen_tab(workspace, tab),
            ClosedItem::Workspace(workspace) => self.reopen_workspace(workspace),
        };
        if !ok {
            return false;
        }
        self.dirty = true;
        self.persist();
        true
    }

    fn reopen_tab(
        &mut self,
        workspace: Option<crate::model::ids::WorkspaceId>,
        tab: state::PersistedTab,
    ) -> bool {
        let existing = workspace.filter(|id| self.workspace.space(*id).is_some());
        let space = match existing.or(self.workspace.active_space) {
            Some(id) => id,
            None => match self.workspace.add_space("Workspace 1", None) {
                Some(id) => id,
                None => return false,
            },
        };
        let Some(mut snapshot) = state::snapshot_workspace(&self.workspace, space) else {
            return false;
        };
        snapshot.tabs.push(tab);
        let (tabs, specs) = match decode_layout_tabs(snapshot.tabs) {
            Ok(decoded) => decoded,
            Err(_) => return false,
        };
        let old: Vec<_> = self
            .workspace
            .space(space)
            .map(|item| item.tabs.iter().flat_map(|tab| tab.panes()).collect())
            .unwrap_or_default();
        let Some(new_panes) = self.workspace.replace_space_tabs(space, tabs, &specs) else {
            return false;
        };
        for pane in old {
            self.runtimes.remove(&pane);
        }
        self.spawn_restored_panes(&new_panes);
        self.workspace.focus_space(space);
        if let Some(space_ref) = self.workspace.space_mut(space) {
            space_ref.active_tab = space_ref.tabs.last().map(|tab| tab.id);
        }
        true
    }

    fn reopen_workspace(&mut self, workspace: state::PersistedWorkspace) -> bool {
        let Some(space) = self
            .workspace
            .add_space(&workspace.title, workspace.accent.clone())
        else {
            return false;
        };
        let (tabs, specs) = match decode_layout_tabs(workspace.tabs) {
            Ok(decoded) => decoded,
            Err(_) => {
                self.workspace.remove_space(space);
                return false;
            }
        };
        let Some(new_panes) = self.workspace.replace_space_tabs(space, tabs, &specs) else {
            self.workspace.remove_space(space);
            return false;
        };
        self.spawn_restored_panes(&new_panes);
        self.workspace.focus_space(space);
        true
    }
}
