// SPDX-License-Identifier: GPL-3.0-or-later

//! Empty workspace action row node.

use crate::i18n::{keys, text};
use crate::model::sidebar::SidebarItem;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::super::model::{A11yNode, A11yRole};
use super::bounds_for;

pub(super) fn push_empty(
    nodes: &mut Vec<A11yNode>,
    model: &ChromeModel,
    hit: &HitMap,
    workspace: crate::model::ids::WorkspaceId,
) {
    let item = SidebarItem::WorkspaceNewTerminal(workspace);
    nodes.push(A11yNode {
        id: format!("workspace-empty-{}", workspace.get()),
        role: A11yRole::Button,
        name: text(model.lang, keys::common::SIDEBAR_NEW_TERMINAL).to_owned(),
        description: String::new(),
        expanded: None,
        selected: false,
        focused: model.sidebar.model.focus.as_ref() == Some(&item),
        bounds: bounds_for(hit, &item),
    });
}
