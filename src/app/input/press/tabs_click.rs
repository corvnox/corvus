// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared chrome hit helper, sidebar item activation and rename prompts.

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;

use super::super::super::state::CorvusApp;

pub(super) fn contains(rect: Option<Rect>, x: i32, y: i32) -> bool {
    rect.is_some_and(|rect| rect.contains(x, y))
}

pub(crate) fn activate_item(app: &mut CorvusApp, item: SidebarItem) {
    match item {
        SidebarItem::Workspace(workspace) => app.focus_workspace(workspace),
        SidebarItem::WorkspaceToggle(workspace) => {
            app.sidebar.toggle_workspace(workspace);
            app.persist();
            app.dirty = true;
        }
        SidebarItem::WorkspaceNewTerminal(workspace) => {
            app.new_terminal_in_workspace(workspace);
        }
        SidebarItem::Terminal { tab, .. } => app.focus_tab(tab),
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
