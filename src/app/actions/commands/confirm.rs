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
        }
        self.dirty = true;
    }
}
