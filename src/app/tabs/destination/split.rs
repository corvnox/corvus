// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening terminals in a specific pane split target for drag/drop.
use super::super::super::state::CorvusApp;
use super::labels::{folder_label, ssh_label};
use crate::i18n::keys;
use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::split::Axis;
use crate::terminal::PaneRuntime;
impl CorvusApp {
    /// Splits a pane in `tab` with a new spec placed before/after `target`.
    #[allow(clippy::too_many_arguments)]
    pub fn open_spec_in_split(
        &mut self,
        tab: TabId,
        target: PaneId,
        axis: Axis,
        spec: PaneSpec,
        new_first: bool,
        pending: bool,
    ) -> bool {
        let limit = self.config.layout.max_panes;
        match self
            .workspace
            .split_pane_lead(tab, target, axis, spec.clone(), limit, new_first)
        {
            Ok(pane) => {
                if pending {
                    self.runtimes.insert(pane, PaneRuntime::pending());
                } else {
                    self.spawn_runtime(pane, &spec);
                }
                self.workspace.focus_pane(tab, pane);
                if let Some(workspace) = self.workspace.space_of_tab(tab) {
                    self.sidebar.set_workspace_collapsed(workspace, false);
                }
                self.dismiss_overlays();
                self.dirty = true;
                self.persist();
                true
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_SPLIT_FAILED,
                    &[("error", &error.to_string())],
                ));
                false
            }
        }
    }
    /// Opens a canonical folder path as a split in `tab` at `target`.
    pub fn open_folder_in_split(
        &mut self,
        tab: TabId,
        target: PaneId,
        axis: Axis,
        path: &std::path::Path,
        new_first: bool,
    ) -> bool {
        let Ok(canonical) = crate::app::open_folder(path, self.language) else {
            self.notice = Some(self.tr(keys::notice::NOTICE_FOLDER_INVALID).to_owned());
            return false;
        };
        let label = folder_label(&canonical);
        let _ = label;
        self.open_spec_in_split(
            tab,
            target,
            axis,
            PaneSpec::local(Some(canonical)),
            new_first,
            false,
        )
    }
    /// Opens an SSH profile as a pending split in `tab` (never auto-connects).
    pub fn open_ssh_pending_in_split(
        &mut self,
        tab: TabId,
        target: PaneId,
        axis: Axis,
        name: &str,
        new_first: bool,
    ) -> bool {
        let title = ssh_label(self, name);
        let _ = title;
        self.open_spec_in_split(
            tab,
            target,
            axis,
            PaneSpec::ssh(name.to_owned()),
            new_first,
            true,
        )
    }
}
