// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipboard paste with bounded size and explicit confirmation.

use crate::app::modal::{ConfirmAction, confirm_modal};
use crate::app::state::CorvusApp;
use crate::i18n::keys;
use crate::model::sanitize::sanitize_text;

/// Maximum clipboard text bytes accepted for paste.
pub const MAX_CLIPBOARD_BYTES: usize = 64 * 1024;

impl CorvusApp {
    /// Reads clipboard text and opens a paste confirmation for the active pane.
    pub fn paste_clipboard(&mut self) {
        let Some(tab) = self.workspace.active() else {
            return;
        };
        self.paste_clipboard_for(tab.active_pane);
    }

    /// Reads clipboard text and opens a paste confirmation for `pane`.
    pub fn paste_clipboard_for(&mut self, pane: crate::model::ids::PaneId) {
        let text = match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
            Ok(text) if !text.is_empty() => text,
            _ => {
                self.notice = Some(self.tr(keys::notice::NOTICE_CLIPBOARD_EMPTY).to_owned());
                return;
            }
        };
        if text.len() > MAX_CLIPBOARD_BYTES {
            self.notice = Some(self.tr(keys::notice::NOTICE_CLIPBOARD_TOO_LARGE).to_owned());
            return;
        }
        let preview = sanitize_text(&text, 240).unwrap_or_default();
        let body = self.tr(keys::modal::MODAL_PASTE_CLIPBOARD_BODY);
        self.modal = Some(confirm_modal(
            self.language,
            self.tr(keys::modal::MODAL_PASTE_CLIPBOARD_TITLE),
            body,
            Some(preview),
            ConfirmAction::PasteClipboard { pane, text },
        ));
        self.begin_overlay_motion();
        self.dirty = true;
    }

    /// Requests paste confirmation for tests and scripts with explicit text.
    pub fn request_paste_text(&mut self, pane: crate::model::ids::PaneId, text: &str) {
        if text.is_empty() || text.len() > MAX_CLIPBOARD_BYTES {
            self.notice = Some(self.tr(keys::notice::NOTICE_CLIPBOARD_TOO_LARGE).to_owned());
            return;
        }
        let preview = sanitize_text(text, 240).unwrap_or_default();
        let body = self.tr(keys::modal::MODAL_PASTE_CLIPBOARD_BODY);
        self.modal = Some(confirm_modal(
            self.language,
            self.tr(keys::modal::MODAL_PASTE_CLIPBOARD_TITLE),
            body,
            Some(preview),
            ConfirmAction::PasteClipboard {
                pane,
                text: text.to_owned(),
            },
        ));
        self.begin_overlay_motion();
        self.dirty = true;
    }
}
