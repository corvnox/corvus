// SPDX-License-Identifier: GPL-3.0-or-later

//! Persisted workspace and path-list helpers.

use crate::model::workspace::Workspace;

use super::super::model::PersistedWorkspace;
use super::tab::persist_tab;

pub(super) fn persist_space(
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

pub(super) fn paths_to_strings(paths: &[std::path::PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| path.to_str())
        .map(str::to_owned)
        .collect()
}
