// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar tree container and action button nodes.

use crate::i18n::{keys, text};
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::super::model::{A11yNode, A11yRole};

pub(super) fn push_tree_container(nodes: &mut Vec<A11yNode>, model: &ChromeModel) {
    nodes.push(A11yNode {
        id: String::from("sidebar-tree"),
        role: A11yRole::Tree,
        name: text(model.lang, keys::a11y::A11Y_WORKSPACE_TREE).to_owned(),
        description: String::new(),
        expanded: None,
        selected: false,
        focused: model.sidebar.model.keyboard_focused,
        bounds: None,
    });
}

pub(super) fn push_actions(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    let items = [
        (
            "sidebar-toggle",
            keys::chrome::BAR_SIDEBAR_TOGGLE,
            hit.sidebar_toggle,
        ),
        (
            "new-workspace",
            keys::chrome::BAR_NEW_WORKSPACE,
            hit.new_workspace,
        ),
        ("new-tab", keys::chrome::BAR_NEW_TAB, hit.new_tab),
        (
            "manage-ssh",
            keys::common::SIDEBAR_SSH_MANAGE,
            hit.manage_ssh,
        ),
        ("sidebar-search", keys::a11y::A11Y_SEARCH, hit.search),
    ];
    for (id, key, bounds) in items {
        nodes.push(A11yNode {
            id: id.to_owned(),
            role: A11yRole::Button,
            name: text(model.lang, key).to_owned(),
            description: String::new(),
            expanded: None,
            selected: false,
            focused: false,
            bounds,
        });
    }
}
