// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening tabs in an explicit workspace for drag/drop.

use crate::i18n::keys;
use crate::model::ids::WorkspaceId;
use crate::model::pane::PaneSpec;
use crate::terminal::PaneRuntime;

use super::super::super::state::CorvusApp;
use super::labels::{folder_label, ssh_label};

impl CorvusApp {
    /// Opens a spec as a new terminal tab in `workspace`.
    pub fn open_spec_in_workspace(
        &mut self,
        workspace: WorkspaceId,
        spec: PaneSpec,
        title: &str,
        accent: Option<String>,
        pending: bool,
    ) -> bool {
        if !self.workspace.focus_space(workspace) {
            return false;
        }
        let created = self.workspace.add_tab(spec.clone(), title, accent);
        let Some((_, pane)) = created else {
            self.notice = Some(self.tr(keys::notice::NOTICE_TAB_LIMIT).to_owned());
            return false;
        };
        if pending {
            self.runtimes.insert(pane, PaneRuntime::pending());
        } else {
            self.spawn_runtime(pane, &spec);
        }
        self.sidebar.set_workspace_collapsed(workspace, false);
        self.dismiss_overlays();
        self.dirty = true;
        self.persist();
        true
    }

    /// Opens a canonical folder path as a new tab in `workspace`.
    pub fn open_folder_in_workspace(
        &mut self,
        workspace: WorkspaceId,
        path: &std::path::Path,
    ) -> bool {
        let Ok(canonical) = crate::app::open_folder(path, self.language) else {
            self.notice = Some(self.tr(keys::notice::NOTICE_FOLDER_INVALID).to_owned());
            return false;
        };
        let label = folder_label(&canonical);
        self.open_spec_in_workspace(
            workspace,
            PaneSpec::local(Some(canonical)),
            &label,
            None,
            false,
        )
    }

    /// Opens an SSH profile as a pending tab in `workspace` (never auto-connects).
    pub fn open_ssh_pending_in_workspace(&mut self, workspace: WorkspaceId, name: &str) -> bool {
        let title = ssh_label(self, name);
        self.open_spec_in_workspace(
            workspace,
            PaneSpec::ssh(name.to_owned()),
            &title,
            None,
            true,
        )
    }
}
