// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening the detached sessions panel and explicit reattach via daemon IPC.

use std::path::{Path, PathBuf};

use corvnox_session::persist::SessionPaths;

use super::list::list_sessions;

use crate::app::state::CorvusApp;
use crate::i18n::keys;

use super::model::DetachedState;

impl CorvusApp {
    /// Opens detached sessions from the default XDG/override state directory.
    pub fn open_detached_sessions(&mut self) {
        let root = match std::env::var_os("CORVUS_SESSION_DIR") {
            Some(dir) if !dir.is_empty() => PathBuf::from(dir),
            _ => match SessionPaths::from_env() {
                Ok(paths) => paths.root().to_path_buf(),
                Err(error) => {
                    self.notice = Some(self.trf(
                        keys::manager::DETACHED_UNAVAILABLE,
                        &[("error", &error.to_string())],
                    ));
                    return;
                }
            },
        };
        if let Err(error) = self.open_detached_root(&root) {
            self.notice = Some(self.trf(keys::manager::DETACHED_UNAVAILABLE, &[("error", &error)]));
        }
    }

    /// Connects to the daemon rooted at `root` and lists its panes.
    pub fn open_detached_root(&mut self, root: &Path) -> Result<(), String> {
        let paths = SessionPaths::with_root(root);
        let sessions = list_sessions(&paths)?;
        self.context = None;
        self.modal = None;
        self.palette = None;
        self.files = None;
        self.settings = None;
        self.welcome = None;
        self.layouts_panel = None;
        self.detached = Some(DetachedState {
            root: paths.root().to_path_buf(),
            sessions,
            selected: 0,
        });
        self.begin_overlay_motion();
        self.dirty = true;
        Ok(())
    }

    /// Moves the detached session selection by `delta`.
    pub fn detached_move(&mut self, delta: i32) {
        let Some(state) = self.detached.as_mut() else {
            return;
        };
        let count = state.sessions.len();
        if count == 0 {
            return;
        }
        let current = state.selected.min(count - 1) as i32;
        state.selected = (current + delta).clamp(0, count as i32 - 1) as usize;
        self.dirty = true;
    }

    /// Refreshes the detached list from the daemon.
    pub fn detached_refresh(&mut self) {
        let Some(root) = self.detached.as_ref().map(|state| state.root.clone()) else {
            return;
        };
        match list_sessions(&SessionPaths::with_root(&root)) {
            Ok(sessions) => {
                if let Some(state) = self.detached.as_mut() {
                    state.sessions = sessions;
                    state.selected = state.selected.min(state.sessions.len().saturating_sub(1));
                }
            }
            Err(error) => {
                self.notice =
                    Some(self.trf(keys::manager::DETACHED_UNAVAILABLE, &[("error", &error)]));
            }
        }
        self.dirty = true;
    }
}
