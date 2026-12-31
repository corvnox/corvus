// SPDX-License-Identifier: GPL-3.0-or-later

//! Status bar accessibility node.

use crate::ui::model::ChromeModel;

use super::super::model::{A11yNode, A11yRole};

pub(crate) fn push_status(nodes: &mut Vec<A11yNode>, model: &ChromeModel) {
    nodes.push(A11yNode {
        id: String::from("status"),
        role: A11yRole::Status,
        name: format!(
            "{} · {}",
            model.workspaces.items.len(),
            model.tabs.tabs.len()
        ),
        description: model.theme.preset_label().to_owned(),
        expanded: None,
        selected: false,
        focused: false,
        bounds: None,
    });
}
