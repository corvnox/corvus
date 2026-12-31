// SPDX-License-Identifier: GPL-3.0-or-later

//! Opening and dispatching context menu choices.

use crate::model::context::{ContextAction, ContextMenuState};
use crate::model::pane::PaneSpec;

use super::super::super::modal::{ConfirmAction, confirm_modal, rename_prompt};
use super::super::super::state::CorvusApp;

impl CorvusApp {
    /// Builds and opens a context menu at pointer coordinates when a target exists.
    pub fn open_context_at(&mut self, x: i32, y: i32) {
        self.dismiss_overlays();
        if let Some(target) = super::target::context_target_at(self, x, y) {
            self.context = Some(ContextMenuState::open(target, x, y));
            self.dirty = true;
        }
    }

    /// Dispatches a chosen context menu action.
    pub fn dispatch_context(&mut self, action: ContextAction) {
        self.context = None;
        self.modal = None;
        match action {
            ContextAction::OpenHere(path) => self.open_folder_tab(path),
            ContextAction::SplitHere { path, axis } => {
                self.split_active(axis, PaneSpec::local(Some(path)));
            }
            ContextAction::CopyPath(path) => match arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.set_text(path.display().to_string()))
            {
                Ok(()) => self.notice = Some(String::from("ruta copiada")),
                Err(_) => self.notice = Some(String::from("no se pudo copiar la ruta")),
            },
            ContextAction::AddFavorite(path) => {
                if self.sidebar.add_favorite(&path) {
                    self.persist();
                }
            }
            ContextAction::RemoveFavorite(index) => {
                self.modal = Some(confirm_modal(
                    "Quitar favorito",
                    "Se eliminara la carpeta de favoritos.",
                    None,
                    ConfirmAction::DeleteFavorite(index),
                ));
            }
            ContextAction::RemoveRecent(index) => {
                if self.sidebar.remove_recent(index) {
                    self.persist();
                }
            }
            ContextAction::ConnectSsh(name) => self.request_ssh_connect(&name),
            ContextAction::EditSsh(name) => self.open_ssh_edit(&name),
            ContextAction::DuplicateSsh(name) => self.duplicate_ssh(&name),
            ContextAction::DeleteSsh(name) => {
                self.modal = Some(confirm_modal(
                    "Eliminar conexion SSH",
                    &format!("Se eliminara el perfil SSH '{name}'. No se puede deshacer."),
                    None,
                    ConfirmAction::DeleteSsh(name),
                ));
            }
            ContextAction::OpenProfile { index, split } => {
                self.open_profile(index, split);
            }
            ContextAction::FocusSession { tab, pane } => self.focus_pane(tab, pane),
            ContextAction::ClosePane { tab: _, pane } => self.close_pane(pane),
            ContextAction::NewTerminalInWorkspace(workspace) => {
                self.dispatch_workspace_workspace_new(workspace);
            }
            ContextAction::SplitWorkspace { workspace, axis } => {
                self.split_in_workspace(workspace, axis);
            }
            ContextAction::RenameWorkspace(workspace) => self.context_rename_workspace(workspace),
            ContextAction::CloseWorkspace(workspace) => self.close_workspace(workspace),
            ContextAction::RenameTab(tab) => {
                let title = self
                    .workspace
                    .tab(tab)
                    .map(|tab| tab.title.clone())
                    .unwrap_or_default();
                self.modal = Some(rename_prompt(tab, &title));
            }
            ContextAction::TogglePin(tab) => self.toggle_pin(tab),
            ContextAction::CloseTab(tab) => self.close_tab(tab),
            ContextAction::DetachTab(tab) => self.detach_tab(tab),
        }
        self.dirty = true;
    }
}
