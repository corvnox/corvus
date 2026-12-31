// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry builder dispatching per target kind.
use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::super::target::ContextTarget;
use super::folder::folder_items;
use super::item::item;

/// Builds contextual actions for the given element target.
#[must_use]
pub fn build_items(target: &ContextTarget) -> Vec<ContextMenuItem> {
    let mut items = Vec::new();
    match target {
        ContextTarget::Folder {
            path,
            favorite_index,
            recent_index,
        } => return folder_items(path, *favorite_index, *recent_index),
        ContextTarget::Ssh { name } => {
            items.push(item(
                "Conectar",
                ContextAction::ConnectSsh(name.clone()),
                false,
            ));
            items.push(item(
                "Configurar SSH",
                ContextAction::EditSsh(name.clone()),
                false,
            ));
            items.push(item(
                "Duplicar conexión",
                ContextAction::DuplicateSsh(name.clone()),
                false,
            ));
            items.push(item(
                "Eliminar conexión",
                ContextAction::DeleteSsh(name.clone()),
                true,
            ));
        }
        ContextTarget::Profile { index, name: _ } => {
            items.push(item(
                "Abrir en pestaña",
                ContextAction::OpenProfile {
                    index: *index,
                    split: None,
                },
                false,
            ));
            items.push(item(
                "Dividir a la derecha",
                ContextAction::OpenProfile {
                    index: *index,
                    split: Some(Axis::Columns),
                },
                false,
            ));
            items.push(item(
                "Dividir abajo",
                ContextAction::OpenProfile {
                    index: *index,
                    split: Some(Axis::Rows),
                },
                false,
            ));
        }
        ContextTarget::Session { tab, pane } => return super::tab::session_items(*tab, *pane),
        ContextTarget::Workspace { workspace } => {
            return super::workspace::workspace_items(*workspace);
        }
        ContextTarget::Tab { tab } => return super::tab::tab_items(*tab),
    }
    items
}
