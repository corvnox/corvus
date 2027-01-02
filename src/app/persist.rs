// SPDX-License-Identifier: GPL-3.0-or-later

//! Separate state persistence snapshot/save and startup restore.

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
        let mut snapshot = state::snapshot_complete(
            &self.workspace,
            &self.sidebar,
            Some(logical),
            self.layouts.clone(),
            self.recent_actions.clone(),
        );
        snapshot.window_x = self.window_pos.map(|(x, _)| x);
        snapshot.window_y = self.window_pos.map(|(_, y)| y);
        snapshot.default_layout = self.default_layout.clone();
        snapshot.welcome_seen = true;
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
        self.recent_actions = restored.recent_actions;
        self.window_pos = restored.window_pos;
        self.default_layout = restored.default_layout;
        self.welcome_seen = restored.welcome_seen;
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
}
