// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline rename state for workspace and terminal sidebar rows.

use crate::app::state::CorvusApp;
use crate::model::ids::{TabId, WorkspaceId};
use crate::model::sidebar::SidebarItem;

/// Inline rename target kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineTarget {
    /// Workspace title row.
    Workspace(WorkspaceId),
    /// Terminal tab title row.
    Tab(TabId),
}

/// Active inline rename buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlineRename {
    /// Row being renamed.
    pub target: InlineTarget,
    /// Current text buffer.
    pub value: String,
}

impl CorvusApp {
    /// Starts inline rename for a sidebar item when renameable.
    pub fn start_inline_rename(&mut self, item: &SidebarItem) {
        let (target, title) = match item {
            SidebarItem::Workspace(id) | SidebarItem::WorkspaceToggle(id) => (
                InlineTarget::Workspace(*id),
                self.workspace.space(*id).map(|space| space.title.clone()),
            ),
            SidebarItem::Terminal { tab, .. } => (
                InlineTarget::Tab(*tab),
                self.workspace.tab(*tab).map(|tab| tab.title.clone()),
            ),
            _ => return,
        };
        let Some(title) = title else {
            return;
        };
        if let InlineTarget::Workspace(id) = target {
            self.sidebar.set_workspace_collapsed(id, false);
        }
        self.inline_rename = Some(InlineRename {
            target,
            value: title,
        });
        self.search_focused = false;
        self.dirty = true;
    }

    /// Starts inline rename for a terminal tab.
    pub fn start_inline_rename_tab(&mut self, tab: TabId) {
        if let Some(title) = self.workspace.tab(tab).map(|tab| tab.title.clone()) {
            self.inline_rename = Some(InlineRename {
                target: InlineTarget::Tab(tab),
                value: title,
            });
            self.dirty = true;
        }
    }

    /// Applies the inline rename buffer and closes editing.
    pub fn commit_inline_rename(&mut self) {
        let Some(state) = self.inline_rename.take() else {
            return;
        };
        match state.target {
            InlineTarget::Workspace(id) => self.rename_workspace(id, &state.value),
            InlineTarget::Tab(tab) => self.rename_tab(tab, &state.value),
        }
        self.dirty = true;
    }

    /// Cancels inline rename without applying changes.
    pub fn cancel_inline_rename(&mut self) {
        if self.inline_rename.take().is_some() {
            self.dirty = true;
        }
    }
}
