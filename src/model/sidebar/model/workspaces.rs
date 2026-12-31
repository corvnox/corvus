// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace collapse state, sidebar width and keyboard focus helpers.

use crate::model::ids::WorkspaceId;
use crate::model::sidebar::item::SidebarItem;

use super::state::{MAX_COLLAPSED_WORKSPACES, MAX_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH, SidebarModel};

impl SidebarModel {
    /// Whether a workspace is expanded in the sidebar tree.
    #[must_use]
    pub fn is_workspace_expanded(&self, workspace: WorkspaceId) -> bool {
        !self.collapsed_workspaces.contains(&workspace)
    }

    /// Toggles a workspace expand/collapse state, bounded.
    pub fn toggle_workspace(&mut self, workspace: WorkspaceId) {
        if self.collapsed_workspaces.contains(&workspace) {
            self.collapsed_workspaces.remove(&workspace);
        } else if self.collapsed_workspaces.len() < MAX_COLLAPSED_WORKSPACES {
            self.collapsed_workspaces.insert(workspace);
        }
    }

    /// Sets explicit workspace collapse state, bounded.
    pub fn set_workspace_collapsed(&mut self, workspace: WorkspaceId, collapsed: bool) {
        if collapsed {
            if self.collapsed_workspaces.len() < MAX_COLLAPSED_WORKSPACES {
                self.collapsed_workspaces.insert(workspace);
            }
        } else {
            self.collapsed_workspaces.remove(&workspace);
        }
    }

    /// Collapses all given workspaces when any is expanded, otherwise expands all.
    pub fn toggle_all_workspaces(&mut self, ids: &[WorkspaceId]) {
        let any_expanded = ids.iter().any(|id| !self.collapsed_workspaces.contains(id));
        self.collapsed_workspaces.clear();
        if any_expanded {
            for id in ids.iter().take(MAX_COLLAPSED_WORKSPACES) {
                self.collapsed_workspaces.insert(*id);
            }
        }
    }

    /// Removes stale workspace ids from the collapsed set.
    pub fn prune_workspaces(&mut self, valid: &[WorkspaceId]) {
        self.collapsed_workspaces
            .retain(|workspace| valid.contains(workspace));
        if let Some(SidebarItem::Workspace(id) | SidebarItem::WorkspaceToggle(id)) = &self.focus
            && !valid.contains(id)
        {
            self.focus = None;
        }
    }

    /// Sets sidebar width clamped to the logical range.
    pub fn set_sidebar_width(&mut self, width: u32) {
        self.sidebar_width = width.clamp(MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH);
    }

    /// Sets keyboard focus to a sidebar item.
    pub fn focus_item(&mut self, item: Option<SidebarItem>) {
        self.focus = item;
    }
}
