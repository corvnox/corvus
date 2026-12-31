// SPDX-License-Identifier: GPL-3.0-or-later

//! Splitting the active pane and reconnecting pending SSH panes.

use crate::i18n::keys;
use crate::model::ids::PaneId;
use crate::model::pane::{PaneSpec, SessionKind};
use crate::model::split::Axis;
use crate::terminal::{PaneRuntime, SpawnContext, spawn_for};

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Splits the focused pane of the active tab and spawns the new runtime.
    pub fn split_active(&mut self, axis: Axis, spec: PaneSpec) -> Option<PaneId> {
        let tab_id = self.workspace.active_tab_id()?;
        let target = self.workspace.tab(tab_id)?.active_pane;
        let max_panes = self.config.layout.max_panes;
        match self
            .workspace
            .split_pane(tab_id, target, axis, spec.clone(), max_panes)
        {
            Ok(pane) => {
                self.spawn_runtime(pane, &spec);
                self.dismiss_overlays();
                self.dirty = true;
                self.persist();
                Some(pane)
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_SPLIT_FAILED,
                    &[("error", &error.to_string())],
                ));
                None
            }
        }
    }

    /// Reconnects a pending SSH pane after explicit confirmation.
    pub fn connect_pending_pane(&mut self, pane: PaneId) -> bool {
        let Some(spec) = self.workspace.spec(pane).cloned() else {
            return false;
        };
        if spec.kind != SessionKind::Ssh {
            return false;
        }
        let context = SpawnContext {
            profiles: &self.profiles,
            ssh: &self.ssh_store,
            colors: self.theme.terminal_colors(),
            scrollback_lines: 10_000,
        };
        match spawn_for(&spec, 80, 24, &context) {
            Ok(session) => {
                let runtime = PaneRuntime::live(session, 80, 24, spec.cwd.clone());
                self.runtimes.insert(pane, runtime);
                self.dirty = true;
                self.persist();
                true
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_SSH_FAILED,
                    &[("error", &error.to_string())],
                ));
                false
            }
        }
    }
}
