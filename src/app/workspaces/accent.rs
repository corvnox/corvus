// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace accent color editing with strict hex validation.

use crate::i18n::keys;
use crate::model::ids::WorkspaceId;
use crate::theme::is_valid_hex;

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Applies a workspace accent (`#rrggbb`) or clears it when empty.
    pub fn set_workspace_accent(&mut self, workspace: WorkspaceId, raw: &str) -> bool {
        let text = raw.trim();
        let accent = if text.is_empty() {
            None
        } else if is_valid_hex(text) {
            Some(text.to_ascii_lowercase())
        } else {
            self.notice = Some(self.tr(keys::notice::NOTICE_INVALID_ACCENT).to_owned());
            self.dirty = true;
            return false;
        };
        if !self.workspace.set_space_accent(workspace, accent) {
            return false;
        }
        self.persist();
        self.notice = Some(self.tr(keys::notice::NOTICE_ACCENT_SET).to_owned());
        self.dirty = true;
        true
    }
}
