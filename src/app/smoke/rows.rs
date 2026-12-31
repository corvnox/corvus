// SPDX-License-Identifier: GPL-3.0-or-later

//! Counting painted sidebar workspace and terminal rows.

use crate::app::state::CorvusApp;
use crate::model::sidebar::SidebarItem;
use crate::ui::hit::HitMap;

pub(super) fn sidebar_rows(hit: &HitMap) -> (usize, usize) {
    let workspaces = hit
        .sidebar_items
        .iter()
        .filter(|(_, item)| matches!(item, SidebarItem::Workspace(_)))
        .count();
    let terminals = hit
        .sidebar_items
        .iter()
        .filter(|(_, item)| matches!(item, SidebarItem::Terminal { .. }))
        .count();
    (workspaces, terminals)
}

pub(super) fn drop_pixels(app: &CorvusApp, canvas: &window::ui::Canvas) -> usize {
    let Some(rect) = app.drag_overlay_rect() else {
        return 0;
    };
    super::report::count_alpha(canvas, rect)
}
