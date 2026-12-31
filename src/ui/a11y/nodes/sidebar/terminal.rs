// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal tree item node.

use crate::i18n::{format, keys, text};
use crate::model::sidebar::SidebarItem;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::super::model::{A11yNode, A11yRole};
use super::bounds_for;

pub(super) fn push_terminal(
    nodes: &mut Vec<A11yNode>,
    model: &ChromeModel,
    hit: &HitMap,
    data: &crate::ui::model::SidebarTerminalRow,
) {
    let item = SidebarItem::Terminal {
        workspace: data.workspace,
        tab: data.tab,
    };
    let mut desc = vec![data.kind.clone(), data.detail.clone()];
    if data.attention {
        desc.push(text(model.lang, keys::a11y::A11Y_ATTENTION).to_owned());
    }
    if data.pinned {
        desc.push(text(model.lang, keys::a11y::A11Y_PINNED).to_owned());
    }
    if let Some(value) = data.progress {
        desc.push(format(
            model.lang,
            keys::a11y::A11Y_PROGRESS,
            &[("value", &value.to_string())],
        ));
    }
    let focused =
        model.sidebar.model.keyboard_focused && model.sidebar.model.focus.as_ref() == Some(&item);
    nodes.push(A11yNode {
        id: format!("terminal-row-{}", data.tab.get()),
        role: A11yRole::TreeItem,
        name: data.title.clone(),
        description: desc.join(", "),
        expanded: Some(false),
        selected: data.active,
        focused,
        bounds: bounds_for(hit, &item),
    });
}
