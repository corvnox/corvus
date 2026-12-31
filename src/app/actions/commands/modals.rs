// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening theme/palette overlays and requesting SSH connects.

use crate::app::modal::{ConfirmAction, ModalState, confirm_modal, theme_modal};
use crate::app::palette::PaletteState;
use crate::app::state::CorvusApp;

/// Opens the theme panel modal with live preview.
pub(super) fn open_theme_modal(app: &mut CorvusApp) {
    app.context = None;
    app.palette = None;
    app.search_focused = false;
    app.modal = Some(theme_modal(&app.config.theme));
    app.dirty = true;
}

/// Opens the command palette.
pub(super) fn open_palette(app: &mut CorvusApp) {
    app.context = None;
    app.search_focused = false;
    app.modal = None;
    app.palette = Some(PaletteState::new());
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
            self.notice = Some(format!("perfil SSH no encontrado: {name}"));
            return;
        };
        match self.ssh_store.connect_preview(name) {
            Ok(preview) => {
                let line = crate::ssh::preview_line(&preview);
                if self.config.ssh.require_confirmation {
                    self.modal = Some(confirm_modal(
                        "Conectar SSH",
                        &format!("Conectar a {} ({}).", view.label(), view.destination()),
                        Some(line),
                        ConfirmAction::ConnectSsh(name.to_owned()),
                    ));
                    self.dirty = true;
                } else {
                    self.open_ssh_tab(name);
                }
            }
            Err(error) => {
                let state = ConfirmAction::ClosePane;
                self.modal = Some(confirm_modal(
                    "SSH no disponible",
                    &format!("No se pudo preparar SSH: {error}"),
                    None,
                    state,
                ));
                if let Some(ModalState::Confirm(state)) = self.modal.as_mut() {
                    state.action = ConfirmAction::ClosePane;
                }
                self.dirty = true;
            }
        }
    }
}
