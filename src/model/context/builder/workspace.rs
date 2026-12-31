// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace context menu items.

use crate::i18n::keys::context as k;
use crate::i18n::{Language, text};
use crate::model::ids::WorkspaceId;
use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::item::item;

pub(super) fn workspace_items(workspace: WorkspaceId, lang: Language) -> Vec<ContextMenuItem> {
    vec![
        item(
            text(lang, k::CTX_NEW_TERMINAL_HERE),
            ContextAction::NewTerminalInWorkspace(workspace),
            false,
        ),
        item(
            text(lang, k::CTX_SPLIT_RIGHT),
            ContextAction::SplitWorkspace {
                workspace,
                axis: Axis::Columns,
            },
            false,
        ),
        item(
            text(lang, k::CTX_SPLIT_DOWN),
            ContextAction::SplitWorkspace {
                workspace,
                axis: Axis::Rows,
            },
            false,
        ),
        item(
            text(lang, k::CTX_RENAME_WORKSPACE),
            ContextAction::RenameWorkspace(workspace),
            false,
        ),
        item(
            text(lang, k::CTX_CHANGE_ACCENT),
            ContextAction::SetWorkspaceAccent(workspace),
            false,
        ),
        item(
            text(lang, k::CTX_SAVE_LAYOUT),
            ContextAction::SaveWorkspaceLayout(workspace),
            false,
        ),
        item(
            text(lang, k::CTX_RESTORE_LAYOUT),
            ContextAction::RestoreWorkspaceLayout(workspace),
            false,
        ),
        item(
            text(lang, k::CTX_DELETE_LAYOUT),
            ContextAction::DeleteWorkspaceLayout(workspace),
            true,
        ),
        item(
            text(lang, k::CTX_CLOSE_WORKSPACE),
            ContextAction::CloseWorkspace(workspace),
            true,
        ),
    ]
}
