// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the flat accessibility tree from the painted chrome model and hits.

use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::model::{A11yNode, A11yRole, A11yTree};
use super::nodes;

/// Builds an accessibility tree for one painted frame.
#[must_use]
pub fn build(model: &ChromeModel, hit: &HitMap) -> A11yTree {
    let mut nodes = vec![A11yNode {
        id: String::from("window"),
        role: A11yRole::Window,
        name: String::from("Corvus"),
        description: model.theme.preset_label().to_owned(),
        expanded: None,
        selected: false,
        focused: true,
        bounds: None,
    }];
    nodes::push_chrome(&mut nodes, model, hit);
    nodes::push_sidebar(&mut nodes, model, hit);
    nodes::push_panes(&mut nodes, model, hit);
    nodes::push_status(&mut nodes, model);
    nodes::push_overlays(&mut nodes, model, hit);
    A11yTree { nodes }
}
