// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace reorder and terminal tab moves/splits.

use crate::app::state::CorvusApp;
use crate::model::ids::{PaneId, TabId, WorkspaceId};

use super::super::model::{DropTarget, DropZone};
use super::axis_for;

pub(super) fn reorder_workspace(app: &mut CorvusApp, id: WorkspaceId, target: DropTarget) -> bool {
    let DropTarget::WorkspaceSlot { index, .. } = target else {
        return false;
    };
    let Some(src) = app.workspace.spaces.iter().position(|space| space.id == id) else {
        return false;
    };
    let dest = if src < index {
        index.saturating_sub(1)
    } else {
        index
    };
    let max = app.workspace.spaces.len().saturating_sub(1);
    app.workspace.reorder_space(id, dest.min(max))
}

pub(super) fn apply_tab(
    app: &mut CorvusApp,
    src_workspace: WorkspaceId,
    tab: TabId,
    target: DropTarget,
) -> bool {
    match target {
        DropTarget::TabSlot { workspace, index } => {
            if src_workspace == workspace {
                let src = app.workspace.tab_index(tab);
                let adjusted = if src.is_some_and(|i| i < index) {
                    index.saturating_sub(1)
                } else {
                    index
                };
                app.workspace.reorder_tab(tab, adjusted);
                true
            } else {
                app.workspace.move_tab(tab, workspace, Some(index))
            }
        }
        DropTarget::WorkspaceSlot { workspace, .. } | DropTarget::Sidebar { workspace } => {
            app.workspace.move_tab(tab, workspace, None)
        }
        DropTarget::Pane {
            tab: target_tab,
            pane,
            zone,
        } => apply_tab_pane(app, tab, target_tab, pane, zone),
    }
}

fn apply_tab_pane(
    app: &mut CorvusApp,
    source_tab: TabId,
    target_tab: TabId,
    target_pane: PaneId,
    zone: DropZone,
) -> bool {
    if source_tab == target_tab {
        return zone == DropZone::Center && app.workspace.focus_pane(target_tab, target_pane);
    }
    let Some(source_pane) = app.workspace.tab(source_tab).map(|tab| tab.active_pane) else {
        return false;
    };
    match zone {
        DropZone::Center => app.workspace.focus_pane(target_tab, target_pane),
        zone => {
            let (axis, first) = axis_for(zone);
            let max = app.config.layout.max_panes;
            let moved = app.workspace.move_pane_to_split(
                source_tab,
                source_pane,
                target_tab,
                target_pane,
                axis,
                first,
                max,
            );
            if moved {
                app.workspace.focus_pane(target_tab, source_pane);
            }
            moved
        }
    }
}
