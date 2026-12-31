// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar workspace tree and action accessibility nodes.

mod actions;
use tree::bounds_for;
mod empty;
mod terminal;
mod tree;
mod workspace;

use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::model::A11yNode;

pub(crate) fn push_sidebar(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    actions::push_tree_container(nodes, model);
    tree::push_rows(nodes, model, hit);
    actions::push_actions(nodes, model, hit);
}
