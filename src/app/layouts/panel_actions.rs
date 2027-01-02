// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager duplicate/delete/default actions.

use crate::app::state::CorvusApp;
use crate::i18n::{Language, format, keys};
use crate::state::PersistedLayout;

impl CorvusApp {
    /// Duplicates the selected layout under a unique name.
    pub fn layouts_duplicate_selected(&mut self) {
        let Some(layout) = self.layouts_selected() else {
            return;
        };
        let mut name = format!("{}-copy", layout.name);
        let mut suffix = 2usize;
        while self
            .layouts
            .iter()
            .any(|item| item.name == name && item.workspace == layout.workspace)
        {
            if suffix > 32 {
                return;
            }
            name = format!("{}-copy{suffix}", layout.name);
            suffix += 1;
        }
        let duplicate = PersistedLayout {
            name: name.clone(),
            workspace: layout.workspace,
            tabs: layout.tabs,
        };
        if self.layouts.len() >= 16 {
            self.layouts.remove(0);
        }
        self.layouts.push(duplicate);
        self.persist();
        self.notice = Some(format_localized(
            self.language,
            keys::manager::LAYOUTS_DUPLICATED,
            &name,
        ));
        if let Some(state) = self.layouts_panel.as_mut() {
            state.selected = self.layouts.len().saturating_sub(1);
        }
        self.dirty = true;
    }

    /// Deletes the selected layout from its workspace.
    pub fn layouts_delete_selected(&mut self) {
        let Some(layout) = self.layouts_selected() else {
            return;
        };
        let Some(workspace) = layout.workspace.map(crate::model::ids::WorkspaceId::new) else {
            return;
        };
        self.delete_workspace_layout(workspace, &layout.name);
        if let Some(state) = self.layouts_panel.as_mut() {
            state.selected = state.selected.min(self.layouts.len().saturating_sub(1));
        }
    }

    /// Marks or clears the selected layout as default and persists the state.
    pub fn layouts_toggle_default(&mut self) {
        let Some(layout) = self.layouts_selected() else {
            return;
        };
        let Some(workspace) = layout.workspace else {
            return;
        };
        let key = format!("{workspace}:{}", layout.name);
        if self.default_layout.as_deref() == Some(key.as_str()) {
            self.default_layout = None;
        } else {
            self.default_layout = Some(key);
            self.notice = Some(format_localized(
                self.language,
                keys::manager::LAYOUTS_DEFAULT_SET,
                &layout.name,
            ));
        }
        self.persist();
        self.dirty = true;
    }
}

fn format_localized(lang: Language, key: &str, name: &str) -> String {
    format(lang, key, &[("name", name)])
}
