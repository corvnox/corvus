// SPDX-License-Identifier: GPL-3.0-or-later

//! Restoring saved workspace layouts into live tabs and runtimes.

use crate::i18n::keys;
use crate::model::ids::WorkspaceId;
use crate::state::decode_layout_tabs;
use crate::terminal::PaneRuntime;

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Restores a saved layout into `workspace`, replacing its tabs and panes.
    pub fn restore_workspace_layout(&mut self, workspace: WorkspaceId, raw_name: &str) -> bool {
        let Some(name) = super::manage::clean_layout_name(raw_name) else {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_INVALID).to_owned());
            return false;
        };
        let Some(layout) = self
            .layouts
            .iter()
            .find(|item| item.name == name && item.workspace == Some(workspace.get()))
            .cloned()
        else {
            self.notice = Some(self.tr(keys::layout::LAYOUTS_NOT_FOUND).to_owned());
            return false;
        };
        let (tabs, specs) = match decode_layout_tabs(layout.tabs) {
            Ok(decoded) => decoded,
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::layout::LAYOUTS_INVALID,
                    &[("error", &error.to_string())],
                ));
                return false;
            }
        };
        let old: Vec<_> = self
            .workspace
            .space(workspace)
            .map(|space| space.tabs.iter().flat_map(|tab| tab.panes()).collect())
            .unwrap_or_default();
        let Some(new_panes) = self.workspace.replace_space_tabs(workspace, tabs, &specs) else {
            return false;
        };
        for pane in old {
            self.runtimes.remove(&pane);
        }
        for pane in new_panes {
            let Some(spec) = self.workspace.spec(pane).cloned() else {
                continue;
            };
            if spec.kind == crate::model::pane::SessionKind::Ssh {
                self.runtimes.insert(pane, PaneRuntime::pending());
            } else {
                self.spawn_runtime(pane, &spec);
            }
        }
        if let Some(space) = self.workspace.space_mut(workspace) {
            space.active_tab = space.tabs.first().map(|tab| tab.id);
        }
        self.persist();
        self.notice = Some(self.trf(keys::layout::LAYOUTS_RESTORED, &[("name", &name)]));
        self.dirty = true;
        true
    }
}
