// SPDX-License-Identifier: GPL-3.0-or-later

//! Folder context menu items.

use crate::i18n::keys::context as k;
use crate::i18n::{Language, text};
use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::item::item;

pub(super) fn folder_items(
    path: &std::path::Path,
    favorite_index: Option<usize>,
    recent_index: Option<usize>,
    lang: Language,
) -> Vec<ContextMenuItem> {
    let mut items = vec![
        item(
            text(lang, k::CTX_OPEN_HERE),
            ContextAction::OpenHere(path.to_path_buf()),
            false,
        ),
        item(
            text(lang, k::CTX_SPLIT_RIGHT),
            ContextAction::SplitHere {
                path: path.to_path_buf(),
                axis: Axis::Columns,
            },
            false,
        ),
        item(
            text(lang, k::CTX_SPLIT_DOWN),
            ContextAction::SplitHere {
                path: path.to_path_buf(),
                axis: Axis::Rows,
            },
            false,
        ),
    ];
    if let Some(index) = favorite_index {
        items.push(item(
            text(lang, k::CTX_REMOVE_FAVORITE),
            ContextAction::RemoveFavorite(index),
            true,
        ));
    } else {
        items.push(item(
            text(lang, k::CTX_ADD_FAVORITE),
            ContextAction::AddFavorite(path.to_path_buf()),
            false,
        ));
    }
    if let Some(index) = recent_index {
        items.push(item(
            text(lang, k::CTX_REMOVE_RECENT),
            ContextAction::RemoveRecent(index),
            true,
        ));
    }
    items.push(item(
        text(lang, k::CTX_COPY_PATH),
        ContextAction::CopyPath(path.to_path_buf()),
        false,
    ));
    items
}
