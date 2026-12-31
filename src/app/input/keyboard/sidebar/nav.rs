// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar tree keyboard navigation helpers.

use crate::app::state::CorvusApp;
use crate::model::sidebar::SidebarItem;

pub(super) fn move_focus(app: &mut CorvusApp, delta: i32) {
    let items = app.sidebar_nav_items();
    if items.is_empty() {
        return;
    }
    let current = app
        .sidebar
        .focus
        .as_ref()
        .and_then(|focus| items.iter().position(|item| item == focus));
    let next = match current {
        Some(index) => (index as i32 + delta).clamp(0, items.len() as i32 - 1) as usize,
        None if delta >= 0 => 0,
        None => items.len() - 1,
    };
    app.sidebar.focus_item(Some(items[next].clone()));
    app.dirty = true;
}

pub(super) fn focus_edge(app: &mut CorvusApp, end: bool) {
    let items = app.sidebar_nav_items();
    let Some(item) = (if end { items.last() } else { items.first() }) else {
        return;
    };
    app.sidebar.focus_item(Some(item.clone()));
    app.dirty = true;
}

pub(super) fn expand_or_child(app: &mut CorvusApp) {
    let Some(focus) = app.sidebar.focus.clone() else {
        return;
    };
    if let SidebarItem::Workspace(workspace) = focus {
        if !app.sidebar.is_workspace_expanded(workspace) {
            app.sidebar.set_workspace_collapsed(workspace, false);
            app.begin_chevron_motion(workspace, false, true);
            app.persist();
        } else {
            let child = app.sidebar_nav_items().into_iter().find(|item| {
                matches!(item, SidebarItem::Terminal { workspace: w, .. } if *w == workspace)
            });
            if let Some(child) = child {
                app.sidebar.focus_item(Some(child));
            }
        }
        app.dirty = true;
    }
}

pub(super) fn collapse_or_parent(app: &mut CorvusApp) {
    let Some(focus) = app.sidebar.focus.clone() else {
        return;
    };
    match focus {
        SidebarItem::Workspace(workspace) => {
            if app.sidebar.is_workspace_expanded(workspace) {
                app.sidebar.set_workspace_collapsed(workspace, true);
                app.begin_chevron_motion(workspace, true, false);
                app.persist();
                app.dirty = true;
            }
        }
        SidebarItem::Terminal { workspace, .. } => {
            app.sidebar
                .focus_item(Some(SidebarItem::Workspace(workspace)));
            app.dirty = true;
        }
        _ => {}
    }
}
