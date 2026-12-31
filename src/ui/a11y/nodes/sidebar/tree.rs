// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace and terminal tree item dispatch with shared bounds lookup.

use crate::model::sidebar::SidebarItem;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, SidebarRowKind};

use super::super::super::model::A11yNode;
use super::{empty, terminal, workspace};

pub(super) fn bounds_for(hit: &HitMap, item: &SidebarItem) -> Option<crate::geometry::Rect> {
    hit.sidebar_items
        .iter()
        .find(|(_, candidate)| candidate == item)
        .map(|(rect, _)| *rect)
}

pub(super) fn push_rows(nodes: &mut Vec<A11yNode>, model: &ChromeModel, hit: &HitMap) {
    for row in &model.sidebar.rows {
        match &row.kind {
            SidebarRowKind::Workspace(data) => workspace::push_workspace(nodes, model, hit, data),
            SidebarRowKind::Terminal(data) => terminal::push_terminal(nodes, model, hit, data),
            SidebarRowKind::Empty { workspace } => empty::push_empty(nodes, model, hit, *workspace),
        }
    }
}
