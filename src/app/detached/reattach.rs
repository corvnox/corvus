// SPDX-License-Identifier: GPL-3.0-or-later

//! Explicit detached-pane reattach by spawning an interactive daemon attach.

use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::model::pane::{PaneSpec, SessionKind};

impl CorvusApp {
    /// Reattaches the selected daemon pane in a new terminal tab (explicit).
    pub fn detached_reattach_selected(&mut self) {
        let Some(state) = self.detached.as_ref() else {
            return;
        };
        let Some(info) = state
            .sessions
            .get(state.selected.min(state.sessions.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        let root = state.root.clone();
        let bin = std::env::var("CORVUS_SESSION_BIN")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| String::from("corvnox-session"));
        let state_dir = root.display().to_string();
        let args = vec![
            String::from("-c"),
            String::from("stty raw -echo; exec \"$@\""),
            String::from("sh"),
            bin,
            String::from("--state-dir"),
            state_dir,
            String::from("attach"),
            info.id.to_string(),
            String::from("--follow"),
            String::from("--input"),
        ];
        let spec = PaneSpec {
            kind: SessionKind::Local,
            cwd: None,
            ssh_profile: None,
            shell_profile: Some(String::from("detached")),
            program: Some(String::from("/bin/sh")),
            args,
        };
        self.detached = None;
        let title = format!("Detached {}", info.id);
        self.open_spec_tab(spec, &title, None);
        self.notice = Some(self.trf(
            keys::manager::DETACHED_REATTACHED,
            &[("id", &info.id.to_string())],
        ));
        self.dirty = true;
    }
}
