// SPDX-License-Identifier: GPL-3.0-or-later

//! Container nodes for workspace tabs and terminal tabs.

use crate::i18n::text;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::model::{A11yNode, A11yRole};

pub(super) fn list_node(id: &str, key: &str, model: &ChromeModel) -> A11yNode {
    A11yNode {
        id: id.to_owned(),
        role: A11yRole::TabList,
        name: text(model.lang, key).to_owned(),
        description: String::new(),
        expanded: None,
        selected: false,
        focused: false,
        bounds: None,
    }
}

pub(super) fn tab_node(
    id: String,
    name: String,
    description: String,
    selected: bool,
    bounds: Option<crate::geometry::Rect>,
) -> A11yNode {
    A11yNode {
        id,
        role: A11yRole::Tab,
        name,
        description,
        expanded: None,
        selected,
        focused: false,
        bounds,
    }
}

pub(super) fn button_node(
    id: String,
    name: String,
    bounds: Option<crate::geometry::Rect>,
) -> A11yNode {
    A11yNode {
        id,
        role: A11yRole::Button,
        name,
        description: String::new(),
        expanded: None,
        selected: false,
        focused: false,
        bounds,
    }
}

pub(crate) fn push_chrome(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    super::tabs::push_tabs(nodes, model, hit);
}
