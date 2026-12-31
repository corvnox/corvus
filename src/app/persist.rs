// SPDX-License-Identifier: GPL-3.0-or-later

//! Separate state persistence snapshot/save and startup restore.

use std::path::PathBuf;

use crate::i18n::keys;
use crate::model::ids::PaneId;
use crate::model::pane::SessionKind;
use crate::state;
use crate::terminal::PaneRuntime;

use super::state::CorvusApp;

impl CorvusApp {
    /// Saves the separate state file atomically (`0600`), logging failures.
    pub fn persist(&mut self) {
        let logical = (
            ((self.size.0 as f64) / self.scale).round().max(1.0) as u32,
            ((self.size.1 as f64) / self.scale).round().max(1.0) as u32,
        );
        let snapshot = state::snapshot_full(
            &self.workspace,
            &self.sidebar,
            Some(logical),
            self.layouts.clone(),
        );
        if let Err(error) = state::save(&self.state_path, &snapshot) {
            eprintln!("corvus: state save failed: {error}");
        }
    }

    /// Restores tabs, layout and folders from the state file when valid.
    pub(super) fn restore_state(&mut self) {
        let persisted = match state::load(&self.state_path) {
            Ok(Some(persisted)) => persisted,
            Ok(None) => return,
            Err(error) => {
                eprintln!("corvus: ignoring unreadable state: {error}");
                return;
            }
        };
        let restored = match state::decode(persisted) {
            Ok(restored) => restored,
            Err(error) => {
                eprintln!("corvus: ignoring invalid state: {error}");
                return;
            }
        };
        self.workspace = restored.workspace;
        self.sidebar.favorites = restored.sidebar.favorites;
        self.sidebar.recent = restored.sidebar.recent;
        self.sidebar.visible = restored.sidebar.visible;
        self.sidebar.sidebar_width = restored.sidebar.sidebar_width;
        self.sidebar.collapsed_workspaces = restored.sidebar.collapsed_workspaces;
        self.layouts = restored.layouts;
        if let Some((width, height)) = restored.window_size {
            self.size = (width, height);
        }
        let panes: Vec<PaneId> = self.workspace.all_panes();
        for pane in panes {
            let Some(spec) = self.workspace.spec(pane).cloned() else {
                continue;
            };
            if spec.kind == SessionKind::Ssh {
                self.runtimes.insert(pane, PaneRuntime::pending());
                continue;
            }
            self.spawn_local_restored(pane, &spec);
        }
        self.dirty = true;
    }

    fn spawn_local_restored(&mut self, pane: PaneId, spec: &crate::model::pane::PaneSpec) {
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
