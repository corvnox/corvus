// SPDX-License-Identifier: GPL-3.0-or-later

//! Executing confirmed generic actions.

use crate::app::modal::ConfirmAction;
use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Executes a confirmed generic action.
    pub fn confirm_action(&mut self, action: ConfirmAction) {
        self.modal = None;
        match action {
            ConfirmAction::ConnectSsh(name) => {
                let pending = self.workspace.active().and_then(|tab| {
                    let pane = tab.active_pane;
                    let matches = self.workspace.spec(pane).is_some_and(|spec| {
                        spec.kind == crate::model::pane::SessionKind::Ssh
                            && spec.ssh_profile.as_deref() == Some(name.as_str())
                    }) && self
                        .runtimes
                        .get(&pane)
                        .is_some_and(|rt| rt.status == crate::model::pane::PaneStatus::Pending);
                    matches.then_some(pane)
                });
                if let Some(pane) = pending {
                    self.connect_pending_pane(pane);
                } else if !name.is_empty() {
                    self.open_ssh_tab(&name);
                }
            }
            ConfirmAction::DeleteSsh(name) => match self.ssh_store.delete(&name) {
                Ok(()) => {
                    self.refresh_ssh();
                    self.notice = Some(format!("perfil SSH eliminado: {name}"));
                    self.persist();
                }
                Err(error) => self.notice = Some(format!("no se pudo eliminar: {error}")),
            },
            ConfirmAction::DeleteFavorite(index) => {
                if self.sidebar.remove_favorite(index) {
                    self.persist();
                }
            }
            ConfirmAction::DeleteRecent(index) => {
                if self.sidebar.remove_recent(index) {
                    self.persist();
                }
            }
            ConfirmAction::ClosePane => self.close_active_pane(),
            ConfirmAction::CloseWorkspace(workspace) => self.close_workspace(workspace),
            ConfirmAction::CloseTab(tab) => self.close_tab(tab),
            ConfirmAction::PastePath { pane, text } => {
                let sent = self
                    .runtimes
                    .get_mut(&pane)
                    .is_some_and(|runtime| runtime.send_paste(&text).is_ok());
                self.notice = Some(String::from(if sent {
                    "ruta pegada"
                } else {
                    "terminal no disponible"
                }));
            }
        }
        self.dirty = true;
    }
}
