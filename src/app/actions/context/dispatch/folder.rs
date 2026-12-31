// SPDX-License-Identifier: GPL-3.0-or-later

//! Folder, SSH, profile, pane and workspace context actions.

use crate::app::modal::{ConfirmAction, confirm_modal};
use crate::i18n::keys;
use crate::model::context::ContextAction;

use crate::app::state::CorvusApp;

/// Dispatches non-tab context actions; returns false for tab/workspace actions.
pub(super) fn dispatch(app: &mut CorvusApp, action: &ContextAction) -> bool {
    match action {
        ContextAction::CopyPath(path) => {
            let copied = arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.set_text(path.display().to_string()));
            app.notice = Some(
                app.tr(if copied.is_ok() {
                    keys::notice::NOTICE_PATH_COPIED
                } else {
                    keys::notice::NOTICE_COPY_FAILED
                })
                .to_owned(),
            );
        }
        ContextAction::AddFavorite(path) => {
            if app.sidebar.add_favorite(path) {
                app.persist();
            }
        }
        ContextAction::RemoveFavorite(index) => {
            app.modal = Some(confirm_modal(
                app.language,
                app.tr(keys::modal::MODAL_DELETE_FAVORITE_TITLE),
                app.tr(keys::modal::MODAL_DELETE_FAVORITE_BODY),
                None,
                ConfirmAction::DeleteFavorite(*index),
            ));
        }
        ContextAction::RemoveRecent(index) => {
            if app.sidebar.remove_recent(*index) {
                app.persist();
            }
        }
        ContextAction::ConnectSsh(name) => app.request_ssh_connect(name),
        ContextAction::EditSsh(name) => app.open_ssh_edit(name),
        ContextAction::DuplicateSsh(name) => app.duplicate_ssh(name),
        ContextAction::DeleteSsh(name) => {
            let body = app.trf(keys::modal::MODAL_DELETE_SSH_BODY, &[("name", name)]);
            app.modal = Some(confirm_modal(
                app.language,
                app.tr(keys::modal::MODAL_DELETE_SSH_TITLE),
                &body,
                None,
                ConfirmAction::DeleteSsh(name.clone()),
            ));
        }
        ContextAction::OpenProfile { index, split } => {
            app.open_profile(*index, *split);
        }
        ContextAction::FocusSession { tab, pane } => app.focus_pane(*tab, *pane),
        ContextAction::ClosePane { tab: _, pane } => app.close_pane(*pane),
        ContextAction::NewTerminalInWorkspace(workspace) => {
            app.new_terminal_in_workspace(*workspace)
        }
        ContextAction::SplitWorkspace { workspace, axis } => {
            app.split_in_workspace(*workspace, *axis)
        }
        ContextAction::RenameWorkspace(workspace) => app.context_rename_workspace(*workspace),
        ContextAction::CloseWorkspace(workspace) => app.close_workspace(*workspace),
        _ => return false,
    }
    true
}
