// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening theme/palette overlays and requesting SSH connects.

use crate::app::modal::{ConfirmAction, ModalState, confirm_modal, theme_modal};
use crate::app::palette::PaletteState;
use crate::app::state::CorvusApp;
use crate::i18n::keys;

/// Opens the theme panel modal with live preview.
pub(super) fn open_theme_modal(app: &mut CorvusApp) {
    app.context = None;
    app.palette = None;
    app.welcome = None;
    app.layouts_panel = None;
    app.detached = None;
    app.modal = Some(theme_modal(&app.config.theme));
    app.begin_overlay_motion();
    app.dirty = true;
}

/// Opens the command palette.
pub(super) fn open_palette(app: &mut CorvusApp) {
    app.context = None;
    app.modal = None;
    app.welcome = None;
    app.layouts_panel = None;
    app.detached = None;
    app.palette = Some(PaletteState::new());
    app.begin_overlay_motion();
    app.dirty = true;
}

impl CorvusApp {
    /// Opens the theme panel modal with live preview.
    pub fn open_theme_modal(&mut self) {
        open_theme_modal(self);
    }

    /// Opens the command palette.
    pub fn open_palette(&mut self) {
        open_palette(self);
    }

    /// Requests SSH connect with confirmation per config (never auto-connects).
    pub fn request_ssh_connect(&mut self, name: &str) {
        let Some(view) = self.ssh.find(name).cloned() else {
            let text = self.trf(keys::notice::NOTICE_SSH_NOT_FOUND, &[("name", name)]);
            self.notice = Some(text);
            return;
        };
        match self.ssh_store.connect_preview(name) {
            Ok(preview) => {
                let line = crate::ssh::preview_line(&preview);
                if self.config.ssh.require_confirmation {
                    let body = self.trf(
                        keys::modal::MODAL_CONNECT_SSH_BODY,
                        &[
                            ("label", view.label()),
                            ("destination", &view.destination()),
                        ],
                    );
                    self.modal = Some(confirm_modal(
                        self.language,
                        self.tr(keys::modal::MODAL_CONNECT_SSH_TITLE),
                        &body,
                        Some(line),
                        ConfirmAction::ConnectSsh(name.to_owned()),
                    ));
                    self.begin_overlay_motion();
                    self.dirty = true;
                } else {
                    self.open_ssh_tab(name);
                }
            }
            Err(error) => {
                let body = self.trf(
                    keys::modal::MODAL_SSH_UNAVAILABLE_BODY,
                    &[("error", &error.to_string())],
                );
                self.modal = Some(confirm_modal(
                    self.language,
                    self.tr(keys::modal::MODAL_SSH_UNAVAILABLE_TITLE),
                    &body,
                    None,
                    ConfirmAction::ClosePane,
                ));
                if let Some(ModalState::Confirm(state)) = self.modal.as_mut() {
                    state.action = ConfirmAction::ClosePane;
                }
                self.begin_overlay_motion();
                self.dirty = true;
            }
        }
    }
}
