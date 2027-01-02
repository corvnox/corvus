// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmed system-open and quoted-path insertion for selected files.

use crate::app::drop::quote_path;
use crate::app::modal::{ConfirmAction, confirm_modal};
use crate::app::state::CorvusApp;
use crate::i18n::keys;

impl CorvusApp {
    /// Opens a confirmation to open the selected file with a system app.
    pub fn files_open_selected_system(&mut self) {
        let Some(path) = self.files_selected_file() else {
            return;
        };
        let preview = path.display().to_string();
        let modal = confirm_modal(
            self.language,
            self.tr(keys::files::MODAL_OPEN_SYSTEM_TITLE),
            self.tr(keys::files::MODAL_OPEN_SYSTEM_BODY),
            Some(preview),
            ConfirmAction::OpenWithSystem(path),
        );
        self.modal = Some(modal);
        self.files = None;
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Opens a confirmation to insert the quoted selected path into the pane.
    pub fn files_insert_selected(&mut self) {
        let Some(path) = self.files_selected_file() else {
            return;
        };
        let Some(pane) = self.active_text_pane() else {
            return;
        };
        if !self.runtimes.get(&pane).is_some_and(|rt| rt.is_live()) {
            self.notice = Some(self.tr(keys::notice::NOTICE_NO_SESSION).to_owned());
            return;
        }
        let Some(text) = quote_path(&path) else {
            self.notice = Some(self.tr(keys::notice::NOTICE_INVALID_PATH).to_owned());
            return;
        };
        let modal = confirm_modal(
            self.language,
            self.tr(keys::modal::MODAL_PASTE_PATH_TITLE),
            self.tr(keys::modal::MODAL_PASTE_PATH_BODY),
            Some(text.clone()),
            ConfirmAction::PastePath { pane, text },
        );
        self.modal = Some(modal);
        self.files = None;
        self.begin_overlay_motion();
        self.dirty = true;
    }
}
