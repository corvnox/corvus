// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section headers and tree row presses.

use crate::app::drag::{ChromeDragState, DragSource, PendingClick};
use crate::model::sidebar::SidebarItem;

use super::super::super::super::state::CorvusApp;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    for (rect, section) in &app.hit.section_headers {
        if rect.contains(xi, yi) {
            let section = *section;
            app.sidebar.toggle_section(section);
            app.dirty = true;
            return true;
        }
    }
    for (rect, item) in &app.hit.sidebar_items {
        if !rect.contains(xi, yi) {
            continue;
        }
        let item = item.clone();
        press_item(app, item, xi, yi);
        return true;
    }
    false
}

fn press_item(app: &mut CorvusApp, item: SidebarItem, xi: i32, yi: i32) {
    app.search_focused = false;
    app.sidebar.keyboard_focused = true;
    app.sidebar.focus_item(Some(item.clone()));
    let source = match &item {
        SidebarItem::Workspace(id) => Some(DragSource::Workspace(*id)),
        SidebarItem::Terminal { workspace, tab } => Some(DragSource::Tab {
            workspace: *workspace,
            tab: *tab,
        }),
        SidebarItem::Favorite(index) => app
            .sidebar
            .favorites
            .get(*index)
            .cloned()
            .map(DragSource::Folder),
        SidebarItem::Recent(index) => app
            .sidebar
            .recent
            .get(*index)
            .cloned()
            .map(DragSource::Folder),
        SidebarItem::Ssh(name) => Some(DragSource::Ssh(name.clone())),
        SidebarItem::Profile(index) => Some(DragSource::Profile(*index)),
        _ => None,
    };
    if let Some(source) = source {
        app.chrome_drag = Some(ChromeDragState::new(source, (xi, yi)));
    }
    app.pending_click = Some(PendingClick::Sidebar(item));
    app.dirty = true;
}
