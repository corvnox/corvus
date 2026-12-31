// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace tabs, close buttons and terminal tabs nodes.

use crate::i18n::{format, keys, text};
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;

use super::super::model::A11yNode;
use super::chrome::{button_node, list_node, tab_node};
use super::tabs_extra::{push_tabpanel, tab_description};

pub(super) fn push_tabs(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    nodes.push(list_node(
        "workspace-tab-list",
        keys::common::SIDEBAR_WORKSPACES,
        model,
    ));
    for item in &model.workspaces.items {
        let bounds = hit
            .workspaces
            .iter()
            .find(|h| h.workspace == item.workspace)
            .map(|h| h.rect);
        let desc = if item.attention {
            text(model.lang, keys::a11y::A11Y_ATTENTION).to_owned()
        } else {
            String::new()
        };
        nodes.push(tab_node(
            format!("workspace-tab-{}", item.workspace.get()),
            item.title.clone(),
            desc,
            item.active,
            bounds,
        ));
    }
    for hit in &hit.workspaces {
        let Some(close) = hit.close else { continue };
        let title = model
            .workspaces
            .items
            .iter()
            .find(|i| i.workspace == hit.workspace)
            .map(|i| i.title.as_str())
            .unwrap_or("");
        nodes.push(button_node(
            format!("close-workspace-{}", hit.workspace.get()),
            format(
                model.lang,
                keys::a11y::A11Y_CLOSE_WORKSPACE,
                &[("title", title)],
            ),
            Some(close),
        ));
    }
    nodes.push(list_node(
        "terminal-tab-list",
        keys::a11y::A11Y_TERMINAL_TABLIST,
        model,
    ));
    for item in &model.tabs.tabs {
        let bounds = hit.tabs.iter().find(|h| h.tab == item.tab).map(|h| h.rect);
        nodes.push(tab_node(
            format!("terminal-tab-{}", item.tab.get()),
            item.title.clone(),
            tab_description(model, item),
            item.active,
            bounds,
        ));
    }
    for hit in &hit.tabs {
        let Some(close) = hit.close else { continue };
        let title = model
            .tabs
            .tabs
            .iter()
            .find(|i| i.tab == hit.tab)
            .map(|i| i.title.as_str())
            .unwrap_or("");
        nodes.push(button_node(
            format!("close-tab-{}", hit.tab.get()),
            format(model.lang, keys::a11y::A11Y_CLOSE_TAB, &[("title", title)]),
            Some(close),
        ));
    }
    push_tabpanel(nodes, model);
}
