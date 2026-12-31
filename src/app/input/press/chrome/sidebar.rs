// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar border resize, toggle, search and quick-action presses.

use crate::model::palette::CommandAction;

use super::super::super::super::state::{CorvusApp, DragState};
use super::super::tabs_click::contains;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if contains(app.hit.sidebar_resize, xi, yi) {
        app.drag = Some(DragState::Sidebar {
            start_x: xi as f64,
            start_width: app.sidebar.sidebar_width,
        });
        app.dirty = true;
        return true;
    }
    if contains(app.hit.sidebar_toggle, xi, yi) {
        app.toggle_sidebar();
        return true;
    }
    if contains(app.hit.search, xi, yi) {
        app.search_focused = true;
        app.sidebar.keyboard_focused = false;
        app.dirty = true;
        return true;
    }
    if contains(app.hit.sidebar_new_workspace, xi, yi) {
        app.new_workspace();
        return true;
    }
    if contains(app.hit.sidebar_new_terminal, xi, yi) {
        app.run_command(CommandAction::NewTab);
        return true;
    }
    if contains(app.hit.sidebar_toggle_all, xi, yi) {
        let ids: Vec<_> = app.workspace.spaces.iter().map(|space| space.id).collect();
        let any_expanded = ids.iter().any(|id| app.sidebar.is_workspace_expanded(*id));
        app.sidebar.toggle_all_workspaces(&ids);
        for id in &ids {
            app.begin_chevron_motion(*id, any_expanded, !any_expanded);
        }
        app.persist();
        app.dirty = true;
        return true;
    }
    false
}
