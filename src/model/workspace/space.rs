// SPDX-License-Identifier: GPL-3.0-or-later

//! One named workspace tab holding terminal tabs and its active selection.

use crate::model::ids::{TabId, WorkspaceId};
use crate::model::sanitize::{sanitize_or, sanitize_text};
use crate::model::tab::Tab;

/// Maximum display title characters for a workspace.
pub const MAX_SPACE_TITLE_CHARS: usize = 64;

/// One top-level workspace containing multiple terminal tabs.
#[derive(Clone, Debug, PartialEq)]
pub struct Space {
    /// Stable workspace identifier.
    pub id: WorkspaceId,
    /// Display title (sanitized).
    pub title: String,
    /// Optional accent color (`#rrggbb`).
    pub accent: Option<String>,
    /// Terminal tabs opened inside this workspace.
    pub tabs: Vec<Tab>,
    /// Currently active terminal tab in this workspace.
    pub active_tab: Option<TabId>,
}

impl Space {
    /// Creates an empty workspace with a sanitized title.
    #[must_use]
    pub fn new(id: WorkspaceId, title: &str, accent: Option<String>) -> Self {
        Self {
            id,
            title: sanitize_or(title, MAX_SPACE_TITLE_CHARS, "Workspace"),
            accent: crate::model::tab::sanitize_accent(accent),
            tabs: Vec::new(),
            active_tab: None,
        }
    }

    /// Renames the workspace with sanitized bounded text.
    pub fn rename(&mut self, title: &str) {
        if let Some(clean) = sanitize_text(title, MAX_SPACE_TITLE_CHARS) {
            self.title = clean;
        }
    }

    /// Active tab reference when selected and present.
    #[must_use]
    pub fn active(&self) -> Option<&Tab> {
        let id = self.active_tab?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    /// Active tab mutable reference when selected and present.
    #[must_use]
    pub fn active_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active_tab?;
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// Total pane count across all terminal tabs in this workspace.
    #[must_use]
    pub fn pane_count(&self) -> usize {
        self.tabs.iter().map(|tab| tab.panes().len()).sum()
    }
}
