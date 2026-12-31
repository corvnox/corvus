// SPDX-License-Identifier: GPL-3.0-or-later

//! Adding, closing, focusing, cycling and renaming workspaces.

use crate::model::ids::WorkspaceId;

use super::super::model::{MAX_WORKSPACES, Workspace};
use super::super::space::Space;

impl Workspace {
    /// Adds a new empty workspace and focuses it.
    pub fn add_space(&mut self, title: &str, accent: Option<String>) -> Option<WorkspaceId> {
        if self.spaces.len() >= MAX_WORKSPACES {
            return None;
        }
        let id = self.allocate_space();
        self.spaces.push(Space::new(id, title, accent));
        self.active_space = Some(id);
        Some(id)
    }

    /// Removes a workspace and all of its tabs and pane specs.
    pub fn remove_space(&mut self, id: WorkspaceId) -> bool {
        let Some(index) = self.spaces.iter().position(|space| space.id == id) else {
            return false;
        };
        let removed = self.spaces.remove(index);
        for tab in removed.tabs {
            for pane in tab.panes() {
                self.specs.remove(&pane);
            }
        }
        if self.active_space == Some(id) {
            self.active_space = self
                .spaces
                .get(index.min(self.spaces.len().saturating_sub(1)))
                .or_else(|| self.spaces.last())
                .map(|space| space.id);
        }
        true
    }

    /// Focuses a workspace.
    pub fn focus_space(&mut self, id: WorkspaceId) -> bool {
        if self.space(id).is_none() {
            return false;
        }
        self.active_space = Some(id);
        if let Some(space) = self.space_mut(id)
            && let Some(tab) = space.active_mut()
        {
            tab.attention = false;
        }
        true
    }

    /// Sets a workspace accent color (strict `#rrggbb` or clears it).
    pub fn set_space_accent(&mut self, id: WorkspaceId, accent: Option<String>) -> bool {
        let Some(space) = self.space_mut(id) else {
            return false;
        };
        let clean = crate::model::tab::sanitize_accent(accent);
        space.accent = clean;
        true
    }

    /// Renames a workspace with sanitized bounded text.
    pub fn rename_space(&mut self, id: WorkspaceId, title: &str) -> bool {
        let Some(space) = self.space_mut(id) else {
            return false;
        };
        space.rename(title);
        true
    }

    /// Ensures an active workspace exists, creating a default if needed.
    pub fn ensure_space(&mut self) -> WorkspaceId {
        if let Some(id) = self.active_space
            && self.space(id).is_some()
        {
            return id;
        }
        if let Some(space) = self.spaces.first() {
            let id = space.id;
            self.active_space = Some(id);
            return id;
        }
        let title = format!("Workspace {}", self.next_space.max(1));
        self.add_space(&title, None).unwrap_or(WorkspaceId::new(1))
    }
}
