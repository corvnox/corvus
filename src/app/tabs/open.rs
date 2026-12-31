// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening local tabs and specs with sanitized titles.

use std::path::PathBuf;

use crate::i18n::keys;
use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::sanitize::sanitize_or;
use crate::model::tab::MAX_TITLE_CHARS;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Opens a folder as a new local tab and records it as recent.
    pub fn open_folder_tab(&mut self, path: PathBuf) {
        self.sidebar.add_recent(&path);
        let shell = self.tr(keys::messages::TERMINAL_SHELL).to_owned();
        let label = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| sanitize_or(name, MAX_TITLE_CHARS, &shell))
            .unwrap_or(shell);
        let spec = PaneSpec::local(Some(path));
        self.open_spec_tab(spec, &label, None);
    }

    /// Opens a local shell tab in the current directory.
    pub fn open_default_tab(&mut self) {
        let cwd = std::env::current_dir().ok();
        if let Some(path) = &cwd {
            self.sidebar.add_recent(path);
        }
        let spec = PaneSpec::local(cwd);
        let title = self.tr(keys::messages::TERMINAL_SHELL).to_owned();
        self.open_spec_tab(spec, &title, None);
    }

    /// Ensures at least one tab exists and the active tab is valid.
    pub fn ensure_tab(&mut self) {
        if self.workspace.spaces.is_empty() {
            self.open_default_tab();
            return;
        }
        let space_id = self.workspace.ensure_space();
        let has_tabs = self
            .workspace
            .space(space_id)
            .is_some_and(|space| !space.tabs.is_empty());
        if !has_tabs {
            return;
        }
        let valid = self
            .workspace
            .active_tab_id()
            .and_then(|id| self.workspace.tab(id))
            .is_some();
        if !valid
            && let Some(id) = self
                .workspace
                .space(space_id)
                .and_then(|space| space.tabs.first())
                .map(|tab| tab.id)
        {
            self.workspace.focus_tab(id);
        }
    }

    /// Opens a new tab from a pane specification and spawns its runtime.
    pub fn open_spec_tab(
        &mut self,
        spec: PaneSpec,
        title: &str,
        accent: Option<String>,
    ) -> Option<(TabId, PaneId)> {
        self.scroll.tab = 0;
        let created = self.workspace.add_tab(spec.clone(), title, accent);
        let Some((tab, pane)) = created else {
            self.notice = Some(self.tr(keys::notice::NOTICE_TAB_LIMIT).to_owned());
            return None;
        };
        self.spawn_runtime(pane, &spec);
        self.dismiss_overlays();
        self.dirty = true;
        self.persist();
        Some((tab, pane))
    }
}
