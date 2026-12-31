// SPDX-License-Identifier: GPL-3.0-or-later

//! Entry builder dispatching per target kind with localized labels.

use crate::i18n::keys::context as k;
use crate::i18n::{Language, text};
use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::super::target::ContextTarget;
use super::folder::folder_items;
use super::item::item;

/// Builds contextual actions for the given element target.
#[must_use]
pub fn build_items(target: &ContextTarget, lang: Language) -> Vec<ContextMenuItem> {
    let mut items = Vec::new();
    match target {
        ContextTarget::Folder {
            path,
            favorite_index,
            recent_index,
        } => return folder_items(path, *favorite_index, *recent_index, lang),
        ContextTarget::Ssh { name } => {
            items.push(item(
                text(lang, k::CTX_CONNECT),
                ContextAction::ConnectSsh(name.clone()),
                false,
            ));
            items.push(item(
                text(lang, k::CTX_CONFIGURE_SSH),
                ContextAction::EditSsh(name.clone()),
                false,
            ));
            items.push(item(
                text(lang, k::CTX_DUPLICATE_CONNECTION),
                ContextAction::DuplicateSsh(name.clone()),
                false,
            ));
            items.push(item(
                text(lang, k::CTX_DELETE_CONNECTION),
                ContextAction::DeleteSsh(name.clone()),
                true,
            ));
        }
        ContextTarget::Profile { index, name: _ } => {
            items.push(item(
                text(lang, k::CTX_OPEN_TAB),
                ContextAction::OpenProfile {
                    index: *index,
                    split: None,
                },
                false,
            ));
            items.push(item(
                text(lang, k::CTX_SPLIT_RIGHT),
                ContextAction::OpenProfile {
                    index: *index,
                    split: Some(Axis::Columns),
                },
                false,
            ));
            items.push(item(
                text(lang, k::CTX_SPLIT_DOWN),
                ContextAction::OpenProfile {
                    index: *index,
                    split: Some(Axis::Rows),
                },
                false,
            ));
        }
        ContextTarget::Session { tab, pane } => {
            return super::tab::session_items(*tab, *pane, lang);
        }
        ContextTarget::Workspace { workspace } => {
            return super::workspace::workspace_items(*workspace, lang);
        }
        ContextTarget::Tab { tab } => return super::tab::tab_items(*tab, lang),
    }
    items
}
