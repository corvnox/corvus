// SPDX-License-Identifier: GPL-3.0-or-later

//! Sub-view builders for workspaces, terminal tabs and the sidebar.

use crate::model::widget::build_tab_widget;
use crate::ssh::ssh_visible;
use crate::ui::model::{SidebarView, TabWidgetSnapshot, WorkspaceTabItem, WorkspaceTabsView};

use super::super::state::CorvusApp;

pub(super) fn workspaces(app: &CorvusApp) -> WorkspaceTabsView {
    WorkspaceTabsView {
        items: app
            .workspace
            .spaces
            .iter()
            .map(|space| WorkspaceTabItem {
                workspace: space.id,
                title: space.title.clone(),
                accent: space.accent.clone(),
                active: app.workspace.active_space == Some(space.id),
                attention: space.tabs.iter().any(|tab| tab.attention),
                terminals: space.tabs.len(),
                panes: space.pane_count(),
            })
            .collect(),
        active: app.workspace.active_space,
    }
}

pub(super) fn tabs(app: &CorvusApp) -> TabWidgetSnapshot {
    build_tab_widget(
        app.workspace.tabs(),
        &app.workspace.specs,
        app.workspace.active_tab_id(),
        |pane| super::panes::cwd_for(app, pane),
        |pane| {
            app.runtimes
                .get(&pane)
                .map(|rt| rt.status)
                .unwrap_or(crate::model::pane::PaneStatus::Pending)
        },
    )
}

pub(super) fn sidebar(app: &CorvusApp) -> SidebarView {
    let pressing = match &app.pending_click {
        Some(crate::app::drag::PendingClick::Sidebar(item)) => Some(item.clone()),
        _ => None,
    };
    let helper = app.ssh.helper.as_ref().map(std::path::PathBuf::from);
    let ssh_visible = ssh_visible(&app.config.ssh, app.ssh.profiles.len(), helper.as_deref());
    SidebarView {
        model: app.sidebar.clone(),
        ssh: app.ssh.clone(),
        profiles: app.profiles.clone(),
        rows: super::sidebar::build_rows(app),
        hover: app.hover_sidebar.clone(),
        pressed: pressing,
        inline_rename: super::sidebar::inline_view(app),
        search_focused: app.search_focused,
        ssh_visible,
    }
}

pub(super) fn notices(app: &CorvusApp) -> Vec<String> {
    let mut list = app.anim.notice_history.clone();
    if let Some(notice) = &app.notice
        && !list.contains(notice)
    {
        list.push(notice.clone());
    }
    list
}
