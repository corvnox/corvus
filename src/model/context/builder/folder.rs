// SPDX-License-Identifier: GPL-3.0-or-later

//! Folder context menu items.

use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::item::item;

pub(super) fn folder_items(
    path: &std::path::Path,
    favorite_index: Option<usize>,
    recent_index: Option<usize>,
) -> Vec<ContextMenuItem> {
    let mut items = Vec::new();
    items.push(item(
        "Abrir Corvnox aquí",
        ContextAction::OpenHere(path.to_path_buf()),
        false,
    ));
    items.push(item(
        "Dividir a la derecha",
        ContextAction::SplitHere {
            path: path.to_path_buf(),
            axis: Axis::Columns,
        },
        false,
    ));
    items.push(item(
        "Dividir abajo",
        ContextAction::SplitHere {
            path: path.to_path_buf(),
            axis: Axis::Rows,
        },
        false,
    ));
    if let Some(index) = favorite_index {
        items.push(item(
            "Quitar de favoritos",
            ContextAction::RemoveFavorite(index),
            true,
        ));
    } else {
        items.push(item(
            "Añadir a favoritos",
            ContextAction::AddFavorite(path.to_path_buf()),
            false,
        ));
    }
    if let Some(index) = recent_index {
        items.push(item(
            "Quitar de recientes",
            ContextAction::RemoveRecent(index),
            true,
        ));
    }
    items.push(item(
        "Copiar ruta",
        ContextAction::CopyPath(path.to_path_buf()),
        false,
    ));
    items
}
