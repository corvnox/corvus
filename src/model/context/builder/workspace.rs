// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace context menu items.

use crate::model::ids::WorkspaceId;
use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::item::item;

pub(super) fn workspace_items(workspace: WorkspaceId) -> Vec<ContextMenuItem> {
    vec![
        item(
            "Nuevo terminal aquí",
            ContextAction::NewTerminalInWorkspace(workspace),
            false,
        ),
        item(
            "Dividir a la derecha",
            ContextAction::SplitWorkspace {
                workspace,
                axis: Axis::Columns,
            },
            false,
        ),
        item(
            "Dividir abajo",
            ContextAction::SplitWorkspace {
                workspace,
                axis: Axis::Rows,
            },
            false,
        ),
        item(
            "Renombrar workspace",
            ContextAction::RenameWorkspace(workspace),
            false,
        ),
        item(
            "Cerrar workspace",
            ContextAction::CloseWorkspace(workspace),
            true,
        ),
    ]
}
