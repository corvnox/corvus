// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu item constructor helper.

use super::super::action::ContextAction;
use super::super::item::ContextMenuItem;

pub(super) fn item(label: &str, action: ContextAction, danger: bool) -> ContextMenuItem {
    ContextMenuItem {
        label: label.to_owned(),
        action,
        danger,
        enabled: true,
    }
}
