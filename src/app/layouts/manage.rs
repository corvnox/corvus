// SPDX-License-Identifier: GPL-3.0-or-later

//! Deleting and querying saved workspace layouts.

use crate::i18n::keys;
use crate::model::ids::WorkspaceId;

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Deletes a saved layout by workspace and name.
    pub fn delete_workspace_layout(&mut self, workspace: WorkspaceId, raw_name: &str) -> bool {
        let Some(name) = clean_layout_name(raw_name) else {
            return false;
        };
        let before = self.layouts.len();
        self.layouts
            .retain(|item| !(item.name == name && item.workspace == Some(workspace.get())));
        if self.layouts.len() == before {
            return false;
        }
        self.persist();
        self.notice = Some(self.trf(keys::layout::LAYOUTS_DELETED, &[("name", &name)]));
        self.dirty = true;
        true
    }

    /// Latest saved layout name for a workspace, if any.
    #[must_use]
    pub fn latest_layout_name(&self, workspace: WorkspaceId) -> Option<&str> {
        self.layouts
            .iter()
            .rev()
            .find(|item| item.workspace == Some(workspace.get()))
            .map(|item| item.name.as_str())
    }
}

/// Validates a bounded layout name.
#[must_use]
pub(super) fn clean_layout_name(raw: &str) -> Option<String> {
    let text = raw.trim();
    if text.is_empty() || text.chars().count() > 64 || text.chars().any(char::is_control) {
        return None;
    }
    Some(text.to_owned())
}
