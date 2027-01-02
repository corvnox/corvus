// SPDX-License-Identifier: GPL-3.0-or-later
//! Workspace lifecycle actions: new, close, focus, cycle, split, rename.
use super::super::state::CorvusApp;
use crate::app::state::FocusArea;
use crate::i18n::keys;
use crate::model::ids::WorkspaceId;
impl CorvusApp {
    /// Creates a new workspace with a default terminal tab and focuses it.
    pub fn new_workspace(&mut self) {
        self.scroll.workspace = 0;
        let title = self.trf(
            keys::messages::WORKSPACE_DEFAULT,
            &[("n", &(self.workspace.spaces.len() + 1).to_string())],
        );
        if self.workspace.add_space(&title, None).is_none() {
            self.notice = Some(self.tr(keys::notice::NOTICE_WORKSPACE_LIMIT).to_owned());
            return;
        }
        self.open_default_tab();
        self.dirty = true;
        self.persist();
    }
    /// Focuses a workspace tab.
    pub fn focus_workspace(&mut self, workspace: WorkspaceId) {
        self.scroll.workspace = 0;
        self.focus_area = FocusArea::Workspaces;
        if self.workspace.focus_space(workspace) {
            self.dirty = true;
            self.persist();
        }
    }
    /// Cycles focus across workspaces.
    pub fn cycle_workspace(&mut self, backwards: bool) {
        self.scroll.workspace = 0;
        self.workspace.cycle_space(backwards);
        self.dirty = true;
        self.persist();
    }
    /// Closes a workspace and drops all of its pane runtimes.
    pub fn close_workspace(&mut self, workspace: WorkspaceId) {
        if let Some(snapshot) = crate::state::snapshot_workspace(&self.workspace, workspace) {
            self.push_closed(crate::app::reopen::ClosedItem::Workspace(snapshot));
        }
        let panes: Vec<_> = self
            .workspace
            .space(workspace)
            .map(|space| space.tabs.iter().flat_map(|tab| tab.panes()).collect())
            .unwrap_or_default();
        if !self.workspace.remove_space(workspace) {
            return;
        }
        for pane in panes {
            self.runtimes.remove(&pane);
        }
        self.sidebar.set_workspace_collapsed(workspace, false);
        let valid: Vec<_> = self.workspace.spaces.iter().map(|space| space.id).collect();
        self.sidebar.prune_workspaces(&valid);
        self.ensure_tab();
        self.dirty = true;
        self.persist();
    }
    /// Closes the focused workspace.
    pub fn close_active_workspace(&mut self) {
        if let Some(workspace) = self.workspace.active_space {
            self.close_workspace(workspace);
        }
    }
    /// Opens a new terminal tab in the given workspace and focuses it.
    pub fn new_terminal_in_workspace(&mut self, workspace: WorkspaceId) {
        if self.workspace.focus_space(workspace) {
            self.sidebar.set_workspace_collapsed(workspace, false);
            self.open_default_tab();
        }
    }
    /// Splits the active pane of a workspace, or opens a terminal if empty.
    pub fn split_in_workspace(&mut self, workspace: WorkspaceId, axis: crate::model::split::Axis) {
        if !self.workspace.focus_space(workspace) {
            return;
        }
        let has_tab = self
            .workspace
            .space(workspace)
            .is_some_and(|space| space.active().is_some());
        if !has_tab {
            self.new_terminal_in_workspace(workspace);
            return;
        }
        let spec = crate::model::pane::PaneSpec::local(self.active_cwd());
        self.split_active(axis, spec);
    }
    /// Renames a workspace with sanitized bounded text.
    pub fn rename_workspace(&mut self, workspace: WorkspaceId, title: &str) {
        if self.workspace.rename_space(workspace, title) {
            self.dirty = true;
            self.persist();
        }
    }
}
