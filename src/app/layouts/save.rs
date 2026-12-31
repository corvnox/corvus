// SPDX-License-Identifier: GPL-3.0-or-later

//! Saving named workspace layouts.

use crate::i18n::keys;
use crate::model::ids::WorkspaceId;
use crate::state::{PersistedLayout, snapshot_workspace};

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Saves the current tabs of `workspace` as a named layout.
    pub fn save_workspace_layout(&mut self, workspace: WorkspaceId, raw_name: &str) -> bool {
        let Some(name) = super::manage::clean_layout_name(raw_name) else {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_INVALID).to_owned());
            return false;
        };
        let Some(snapshot) = snapshot_workspace(&self.workspace, workspace) else {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_NOT_FOUND).to_owned());
            return false;
        };
        let layout = PersistedLayout {
            name: name.clone(),
            workspace: Some(workspace.get()),
            tabs: snapshot.tabs,
        };
        if let Some(existing) = self
            .layouts
            .iter_mut()
            .find(|item| item.name == name && item.workspace == Some(workspace.get()))
        {
            *existing = layout;
        } else {
            if self.layouts.len() >= 16 {
                self.layouts.remove(0);
            }
            self.layouts.push(layout);
        }
        self.persist();
        self.notice = Some(self.trf(keys::layout::LAYOUTS_SAVED, &[("name", &name)]));
        self.dirty = true;
        true
    }
}
