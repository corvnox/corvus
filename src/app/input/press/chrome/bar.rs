// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace bar and terminal tab strip presses.

use crate::app::drag::{ChromeDragState, DragSource, PendingClick};
use crate::model::palette::CommandAction;

use super::super::super::super::state::CorvusApp;
use super::super::tabs_click::contains;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    for hit in &app.hit.workspaces {
        if hit.close.is_some_and(|close| close.contains(xi, yi)) {
            let workspace = hit.workspace;
            app.close_workspace(workspace);
            return true;
        }
    }
    for hit in &app.hit.workspaces {
        if hit.rect.contains(xi, yi) {
            let workspace = hit.workspace;
            app.sidebar.keyboard_focused = false;
            app.pending_click = Some(PendingClick::Workspace(workspace));
            app.chrome_drag = Some(ChromeDragState::new(
                DragSource::Workspace(workspace),
                (xi, yi),
            ));
            app.dirty = true;
            return true;
        }
    }
    if contains(app.hit.new_workspace, xi, yi) {
        app.new_workspace();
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
    if contains(app.hit.quick_open_button, xi, yi) {
        app.open_quick_open();
        return true;
    }
    if contains(app.hit.files_button, xi, yi) {
        app.open_files_panel();
        return true;
    }
    if contains(app.hit.settings_button, xi, yi) {
        app.open_settings();
        return true;
    }
    if contains(app.hit.welcome_button, xi, yi) {
        app.open_welcome();
        return true;
    }
    for tab_hit in &app.hit.tabs {
        if tab_hit.close.is_some_and(|close| close.contains(xi, yi)) {
            let tab = tab_hit.tab;
            app.sidebar.keyboard_focused = false;
            app.close_tab(tab);
            return true;
        }
    }
    for tab_hit in &app.hit.tabs {
        if tab_hit.rect.contains(xi, yi) {
            let tab = tab_hit.tab;
            app.sidebar.keyboard_focused = false;
            let workspace = app
                .workspace
                .active_space
                .unwrap_or(crate::model::ids::WorkspaceId::new(1));
            app.pending_click = Some(PendingClick::Tab(tab));
            app.chrome_drag = Some(ChromeDragState::new(
                DragSource::Tab { workspace, tab },
                (xi, yi),
            ));
            app.dirty = true;
            return true;
        }
    }
    false
}
