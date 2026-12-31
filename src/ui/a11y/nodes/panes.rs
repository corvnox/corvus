// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal pane accessibility nodes.

use crate::i18n::{format, keys};
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::model::{A11yNode, A11yRole};

pub(crate) fn push_panes(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    for (rect, pane) in &hit.panes {
        let info = model.panes.panes.get(pane);
        let title = info.map(|i| i.label.as_str()).unwrap_or("");
        let selected = model.panes.active_pane == Some(*pane);
        nodes.push(A11yNode {
            id: format!("pane-{}", pane.get()),
            role: A11yRole::Terminal,
            name: format(model.lang, keys::a11y::A11Y_PANE, &[("title", title)]),
            description: info.map(|i| i.detail.clone()).unwrap_or_default(),
            expanded: None,
            selected,
            focused: selected,
            bounds: Some(*rect),
        });
    }
}
