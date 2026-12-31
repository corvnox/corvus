// SPDX-License-Identifier: GPL-3.0-or-later

//! Snapshot conversion from the live workspace/sidebar into persisted DTOs.

use crate::model::ids::PaneId;
use crate::model::pane::{PaneSpec, SessionKind};
use crate::model::sidebar::SidebarModel;
use crate::model::split::{Axis, PaneNode};
use crate::model::workspace::Workspace;

use super::model::{
    PersistedAxis, PersistedKind, PersistedNode, PersistedPane, PersistedState, PersistedTab,
    STATE_VERSION,
};

/// Captures the workspace and sidebar into a sanitized persisted document.
#[must_use]
pub fn snapshot(workspace: &Workspace, sidebar: &SidebarModel) -> PersistedState {
    let tabs = workspace
        .tabs
        .iter()
        .map(|tab| {
            let panes = tab
                .panes()
                .into_iter()
                .filter_map(|pane| {
                    let spec = workspace.spec(pane)?;
                    Some(persist_pane(pane, spec))
                })
                .collect();
            PersistedTab {
                id: tab.id.get(),
                title: tab.title.clone(),
                accent: tab.accent.clone(),
                pinned: tab.pinned,
                active_pane: tab.active_pane.get(),
                zoomed: tab.zoomed,
                root: persist_node(tab.tree.root()),
                panes,
            }
        })
        .collect();
    PersistedState {
        version: STATE_VERSION,
        active_tab: workspace.active_tab.map(|id| id.get()),
        sidebar_visible: sidebar.visible,
        favorites: paths_to_strings(&sidebar.favorites),
        recent: paths_to_strings(&sidebar.recent),
        tabs,
    }
}

fn persist_pane(pane: PaneId, spec: &PaneSpec) -> PersistedPane {
    PersistedPane {
        id: pane.get(),
        kind: match spec.kind {
            SessionKind::Local => PersistedKind::Local,
            SessionKind::Ssh => PersistedKind::Ssh,
        },
        cwd: spec
            .cwd
            .as_ref()
            .and_then(|path| path.to_str())
            .map(str::to_owned),
        ssh_profile: spec.ssh_profile.clone(),
        shell_profile: spec.shell_profile.clone(),
        program: spec.program.clone(),
        args: spec.args.clone(),
    }
}

fn persist_node(node: &PaneNode) -> PersistedNode {
    match node {
        PaneNode::Leaf(pane) => PersistedNode::Leaf { pane: pane.get() },
        PaneNode::Split(split) => PersistedNode::Split {
            id: split.id.get(),
            axis: match split.axis {
                Axis::Columns => PersistedAxis::Columns,
                Axis::Rows => PersistedAxis::Rows,
            },
            ratio: split.ratio,
            first: Box::new(persist_node(&split.first)),
            second: Box::new(persist_node(&split.second)),
        },
    }
}

fn paths_to_strings(paths: &[std::path::PathBuf]) -> Vec<String> {
    paths
        .iter()
        .filter_map(|path| path.to_str())
        .map(str::to_owned)
        .collect()
}
