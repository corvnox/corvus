// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal tab descriptions and tabpanel accessibility nodes.

use crate::i18n::{format, keys, text};
use crate::model::widget::TabWidgetItem;
use crate::ui::model::ChromeModel;

use super::super::model::{A11yNode, A11yRole};

pub(super) fn tab_description(model: &ChromeModel, item: &TabWidgetItem) -> String {
    let mut parts = Vec::new();
    if item.attention {
        parts.push(text(model.lang, keys::a11y::A11Y_ATTENTION).to_owned());
    }
    if item.pinned {
        parts.push(text(model.lang, keys::a11y::A11Y_PINNED).to_owned());
    }
    if let Some(value) = item.progress {
        parts.push(format(
            model.lang,
            keys::a11y::A11Y_PROGRESS,
            &[("value", &value.to_string())],
        ));
    }
    if item.panes > 1 {
        parts.push(format(
            model.lang,
            keys::chrome::TABS_PANES,
            &[("count", &item.panes.to_string())],
        ));
    }
    parts.join(", ")
}

pub(super) fn push_tabpanel(nodes: &mut Vec<A11yNode>, model: &ChromeModel) {
    let Some(tab) = model.tabs.active else {
        return;
    };
    let name = model
        .tabs
        .tabs
        .iter()
        .find(|item| item.tab == tab)
        .map(|item| item.title.clone())
        .unwrap_or_default();
    let description = if model.panes.zoomed {
        text(model.lang, keys::a11y::A11Y_ZOOM).to_owned()
    } else {
        String::new()
    };
    nodes.push(A11yNode {
        id: format!("terminal-tabpanel-{}", tab.get()),
        role: A11yRole::TabPanel,
        name,
        description,
        expanded: None,
        selected: true,
        focused: false,
        bounds: None,
    });
}
