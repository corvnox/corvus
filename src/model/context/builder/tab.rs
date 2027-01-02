// SPDX-License-Identifier: GPL-3.0-or-later

//! Session and tab context menu items.

use crate::i18n::keys::context as k;
use crate::i18n::{Language, text};
use crate::model::ids::{PaneId, TabId};
use crate::model::split::Axis;

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::item::item;

pub(super) fn session_items(tab: TabId, pane: PaneId, lang: Language) -> Vec<ContextMenuItem> {
    vec![
        item(
            text(lang, k::CTX_COPY_SELECTION),
            ContextAction::CopySelection(pane),
            false,
        ),
        item(
            text(lang, k::CTX_PASTE),
            ContextAction::PasteClipboard(pane),
            false,
        ),
        item(
            text(lang, k::CTX_SPLIT_RIGHT),
            ContextAction::SplitPane {
                tab,
                pane,
                axis: Axis::Columns,
            },
            false,
        ),
        item(
            text(lang, k::CTX_SPLIT_DOWN),
            ContextAction::SplitPane {
                tab,
                pane,
                axis: Axis::Rows,
            },
            false,
        ),
        item(
            text(lang, k::CTX_ZOOM_PANE),
            ContextAction::ToggleZoomPane { tab, pane },
            false,
        ),
        item(
            text(lang, k::CTX_FOCUS_SESSION),
            ContextAction::FocusSession { tab, pane },
            false,
        ),
        item(
            text(lang, k::CTX_CLOSE_PANE),
            ContextAction::ClosePane { tab, pane },
            true,
        ),
    ]
}

pub(super) fn tab_items(tab: TabId, lang: Language) -> Vec<ContextMenuItem> {
    vec![
        item(
            text(lang, k::CTX_RENAME_TAB),
            ContextAction::RenameTab(tab),
            false,
        ),
        item(
            text(lang, k::CTX_TOGGLE_PIN),
            ContextAction::TogglePin(tab),
            false,
        ),
        item(
            text(lang, k::CTX_DETACH),
            ContextAction::DetachTab(tab),
            false,
        ),
        item(
            text(lang, k::CTX_CLOSE_TAB),
            ContextAction::CloseTab(tab),
            true,
        ),
    ]
}
