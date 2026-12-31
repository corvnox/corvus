// SPDX-License-Identifier: GPL-3.0-or-later

//! Capturing workspaces, terminal tabs and sidebar into a persisted document.

use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;

use super::super::model::{PersistedState, PersistedWorkspace, STATE_VERSION};
use super::tab::persist_tab;

/// Captures the workspace hierarchy and sidebar into a sanitized document.
#[must_use]
pub fn snapshot(workspace: &Workspace, sidebar: &SidebarModel) -> PersistedState {
    snapshot_with_window(workspace, sidebar, None)
}

/// Captures workspace, sidebar and optional logical window size.
#[must_use]
pub fn snapshot_with_window(
    workspace: &Workspace,
    sidebar: &SidebarModel,
    window: Option<(u32, u32)>,
) -> PersistedState {
    let workspaces = workspace
        .spaces
        .iter()
        .map(|space| PersistedWorkspace {
            id: space.id.get(),
            title: space.title.clone(),
            accent: space.accent.clone(),
            active_tab: space.active_tab.map(|id| id.get()),
            tabs: space
                .tabs
                .iter()
                .map(|tab| persist_tab(workspace, tab))
                .collect(),
        })
        .collect();
    PersistedState {
        version: STATE_VERSION,
        active_workspace: workspace.active_space.map(|id| id.get()),
        active_tab: None,
        sidebar_visible: sidebar.visible,
        window_width: window.map(|(w, _)| w),
        window_height: window.map(|(_, h)| h),
        sidebar_width: Some(sidebar.sidebar_width),
        collapsed_workspaces: workspace
            .spaces
            .iter()
            .filter(|space| sidebar.collapsed_workspaces.contains(&space.id))
            .map(|space| space.id.get())
            .collect(),
        favorites: paths_to_strings(&sidebar.favorites),
        recent: paths_to_strings(&sidebar.recent),
        workspaces,
        tabs: Vec::new(),
    }
}

fn paths_to_strings(paths: &[std::path::PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| path.to_str())
        .map(str::to_owned)
        .collect()
}
