// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace-related context action helpers.

use crate::model::ids::WorkspaceId;

use super::super::super::modal::rename_workspace_prompt;
use super::super::super::state::CorvusApp;

impl CorvusApp {
    pub(super) fn context_rename_workspace(&mut self, workspace: WorkspaceId) {
        let title = self
            .workspace
            .space(workspace)
            .map(|space| space.title.clone())
            .unwrap_or_default();
        self.modal = Some(rename_workspace_prompt(workspace, &title));
    }

    pub(super) fn dispatch_workspace_workspace_new(&mut self, workspace: WorkspaceId) {
        self.new_terminal_in_workspace(workspace);
    }
}
