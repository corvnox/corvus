// SPDX-License-Identifier: GPL-3.0-or-later

//! Spawning restored panes (local live, SSH pending) after reopen.

use crate::app::state::CorvusApp;
use crate::model::ids::PaneId;
use crate::model::pane::SessionKind;
use crate::terminal::PaneRuntime;

impl CorvusApp {
    pub(super) fn spawn_restored_panes(&mut self, panes: &[PaneId]) {
        for pane in panes {
            let Some(spec) = self.workspace.spec(*pane).cloned() else {
                continue;
            };
            if spec.kind == SessionKind::Ssh {
                self.runtimes.insert(*pane, PaneRuntime::pending());
            } else {
                self.spawn_runtime(*pane, &spec);
            }
        }
    }
}
