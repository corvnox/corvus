// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome press handling: buttons, tabs, sidebar rows and dividers.

use crate::geometry::Rect;
use crate::model::palette::CommandAction;
use crate::model::sidebar::SidebarItem;

use super::super::super::state::{CorvusApp, DragState};

/// Returns `true` when a chrome control consumed the press.
pub(super) fn handle_chrome_press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if contains(app.hit.sidebar_toggle, xi, yi) {
        app.toggle_sidebar();
        return true;
    }
    if contains(app.hit.new_tab, xi, yi) {
        app.run_command(CommandAction::NewTab);
        return true;
    }
    if contains(app.hit.manage_ssh, xi, yi) {
        app.open_ssh();
        return true;
    }
    if contains(app.hit.search, xi, yi) {
        app.search_focused = true;
        app.dirty = true;
        return true;
    }
    for tab_hit in &app.hit.tabs {
        if tab_hit.close.is_some_and(|close| close.contains(xi, yi)) {
            let tab = tab_hit.tab;
            app.close_tab(tab);
            return true;
        }
    }
    for tab_hit in &app.hit.tabs {
        if tab_hit.rect.contains(xi, yi) {
            let tab = tab_hit.tab;
            app.focus_tab(tab);
            return true;
        }
    }
    for (rect, section) in &app.hit.section_headers {
        if rect.contains(xi, yi) {
            let section = *section;
            app.sidebar.toggle_section(section);
            app.dirty = true;
            return true;
        }
    }
    for (rect, item) in &app.hit.sidebar_items {
        if rect.contains(xi, yi) {
            let item = item.clone();
            activate_item(app, item);
            return true;
        }
    }
    for divider in &app.hit.dividers {
        if divider.rect.contains(xi, yi) {
            app.drag = Some(DragState {
                split: divider.split,
                area: divider.area,
                axis: divider.axis,
            });
            app.dirty = true;
            return true;
        }
    }
    false
}

fn contains(rect: Option<Rect>, x: i32, y: i32) -> bool {
    rect.is_some_and(|rect| rect.contains(x, y))
}

fn activate_item(app: &mut CorvusApp, item: SidebarItem) {
    match item {
        SidebarItem::Favorite(index) => {
            if let Some(path) = app.sidebar.favorites.get(index).cloned() {
                app.open_folder_tab(path);
            }
        }
        SidebarItem::Recent(index) => {
            if let Some(path) = app.sidebar.recent.get(index).cloned() {
                app.open_folder_tab(path);
            }
        }
        SidebarItem::Ssh(name) => app.request_ssh_connect(&name),
        SidebarItem::Profile(index) => {
            app.open_profile(index, None);
        }
        SidebarItem::Session(pane) => {
            if let Some(tab) = app.workspace.tab_of_pane(pane) {
                app.focus_pane(tab, pane);
            }
        }
    }
}
