// SPDX-License-Identifier: GPL-3.0-or-later

//! Capturing workspaces, layouts, terminal tabs and sidebar into persisted DTOs.

use crate::model::ids::WorkspaceId;
use crate::model::sidebar::SidebarModel;
use crate::model::workspace::Workspace;

use super::super::model::{PersistedLayout, PersistedState, PersistedWorkspace, STATE_VERSION};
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
    snapshot_full(workspace, sidebar, window, Vec::new())
}

/// Captures workspace, sidebar, window size and saved layouts.
#[must_use]
pub fn snapshot_full(
    workspace: &Workspace,
    sidebar: &SidebarModel,
    window: Option<(u32, u32)>,
    layouts: Vec<PersistedLayout>,
) -> PersistedState {
    let workspaces = workspace
        .spaces
        .iter()
        .map(|space| persist_space(workspace, space))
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
        layouts,
    }
}

/// Captures one workspace's tabs as a persisted workspace snapshot.
#[must_use]
pub fn snapshot_workspace(
    workspace: &Workspace,
    space_id: WorkspaceId,
) -> Option<PersistedWorkspace> {
    let space = workspace.space(space_id)?;
    Some(persist_space(workspace, space))
}

fn persist_space(
    workspace: &Workspace,
    space: &crate::model::workspace::Space,
) -> PersistedWorkspace {
    PersistedWorkspace {
        id: space.id.get(),
        title: space.title.clone(),
        accent: space.accent.clone(),
        active_tab: space.active_tab.map(|id| id.get()),
        tabs: space
            .tabs
            .iter()
            .map(|tab| persist_tab(workspace, tab))
            .collect(),
    }
}

fn paths_to_strings(paths: &[std::path::PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| path.to_str())
        .map(str::to_owned)
        .collect()
}
