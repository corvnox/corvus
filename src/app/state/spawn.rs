// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane runtime spawning for local, profile and confirmed SSH specs.

use std::path::PathBuf;

use crate::i18n::keys;
use crate::model::ids::PaneId;
use crate::model::pane::PaneSpec;
use crate::terminal::{PaneRuntime, SpawnContext, spawn_for};

use super::super::state::CorvusApp;

impl CorvusApp {
    pub(crate) fn spawn_runtime(&mut self, pane: PaneId, spec: &PaneSpec) {
        let context = SpawnContext {
            profiles: &self.profiles,
            ssh: &self.ssh_store,
            colors: self.theme.terminal_colors(),
            scrollback_lines: 10_000,
        };
        let spawned = spawn_for(spec, 80, 24, &context);
        match spawned {
            Ok(session) => {
                let runtime = PaneRuntime::live(session, 80, 24, spec.cwd.clone());
                self.runtimes.insert(pane, runtime);
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_SESSION_OPEN_FAILED,
                    &[("error", &error.to_string())],
                ));
                self.runtimes.insert(pane, PaneRuntime::pending());
            }
        }
    }

    pub(crate) fn spawn_local_restored(
        &mut self,
        pane: PaneId,
        spec: &crate::model::pane::PaneSpec,
    ) {
        let context = crate::terminal::SpawnContext {
            profiles: &self.profiles,
            ssh: &self.ssh_store,
            colors: self.theme.terminal_colors(),
            scrollback_lines: 10_000,
        };
        match crate::terminal::spawn_for(spec, 80, 24, &context) {
            Ok(session) => {
                let cwd: Option<PathBuf> = spec.cwd.clone();
                self.runtimes
                    .insert(pane, PaneRuntime::live(session, 80, 24, cwd));
            }
            Err(error) => {
                self.notice = Some(self.trf(
                    keys::notice::NOTICE_SESSION_RESTORE_FAILED,
                    &[("error", &error.to_string())],
                ));
                self.runtimes.insert(pane, PaneRuntime::pending());
            }
        }
    }
}
