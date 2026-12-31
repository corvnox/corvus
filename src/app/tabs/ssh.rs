// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening a confirmed SSH profile as a new tab.

use crate::i18n::keys;
use crate::model::pane::PaneSpec;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Opens a confirmed SSH profile as a new tab and spawns its PTY.
    pub fn open_ssh_tab(&mut self, name: &str) -> bool {
        let Some(view) = self.ssh.find(name).cloned() else {
            self.notice = Some(self.trf(keys::notice::NOTICE_SSH_NOT_FOUND, &[("name", name)]));
            return false;
        };
        let spec = PaneSpec::ssh(name.to_owned());
        let icon = view.color.clone();
        let created = self.workspace.add_tab(spec.clone(), view.label(), icon);
        let Some((_, pane)) = created else {
            self.notice = Some(self.tr(keys::notice::NOTICE_TAB_LIMIT).to_owned());
            return false;
        };
        self.spawn_runtime(pane, &spec);
        self.dismiss_overlays();
        self.dirty = true;
        self.persist();
        true
    }
}
