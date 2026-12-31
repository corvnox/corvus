// SPDX-License-Identifier: GPL-3.0-or-later

//! Session and tab context menu items.

use crate::model::ids::{PaneId, TabId};

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;
use super::item::item;

pub(super) fn session_items(tab: TabId, pane: PaneId) -> Vec<ContextMenuItem> {
    vec![
        item(
            "Enfocar sesión",
            ContextAction::FocusSession { tab, pane },
            false,
        ),
        item("Cerrar panel", ContextAction::ClosePane { tab, pane }, true),
    ]
}

pub(super) fn tab_items(tab: TabId) -> Vec<ContextMenuItem> {
    vec![
        item("Renombrar pestaña", ContextAction::RenameTab(tab), false),
        item("Fijar/desfijar", ContextAction::TogglePin(tab), false),
        item("Separar (detach)", ContextAction::DetachTab(tab), false),
        item("Cerrar pestaña", ContextAction::CloseTab(tab), true),
    ]
}
