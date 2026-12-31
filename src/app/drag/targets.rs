// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-region drop target geometry for sidebar, workspace bar, tabs and panes.

use crate::app::state::CorvusApp;
use crate::model::sidebar::SidebarItem;

use super::model::{DragSource, DropTarget, DropZone};

pub(super) fn sidebar_target(app: &CorvusApp, x: i32, y: i32) -> Option<DropTarget> {
    for (rect, item) in &app.hit.sidebar_items {
        if !rect.contains(x, y) {
            continue;
        }
        let workspace = match item {
            SidebarItem::Workspace(id)
            | SidebarItem::WorkspaceToggle(id)
            | SidebarItem::WorkspaceNewTerminal(id) => Some(*id),
            SidebarItem::Terminal { workspace, .. } => Some(*workspace),
            _ => None,
        };
        if let Some(workspace) = workspace {
            return Some(DropTarget::Sidebar { workspace });
        }
    }
    None
}

pub(super) fn workspace_target(app: &CorvusApp, x: i32, y: i32) -> Option<DropTarget> {
    for hit in &app.hit.workspaces {
        if !hit.rect.contains(x, y) {
            continue;
        }
        let Some(index) = app
            .workspace
            .spaces
            .iter()
            .position(|space| space.id == hit.workspace)
        else {
            continue;
        };
        let after = x >= hit.rect.x + hit.rect.width as i32 / 2;
        return Some(DropTarget::WorkspaceSlot {
            workspace: hit.workspace,
            index: index + usize::from(after),
        });
    }
    None
}

pub(super) fn tab_target(
    app: &CorvusApp,
    source: &DragSource,
    x: i32,
    y: i32,
) -> Option<DropTarget> {
    if !matches!(source, DragSource::Tab { .. }) {
        return None;
    }
    let workspace = app.workspace.active_space?;
    for (index, hit) in app.hit.tabs.iter().enumerate() {
        if !hit.rect.contains(x, y) {
            continue;
        }
        let after = x >= hit.rect.x + hit.rect.width as i32 / 2;
        return Some(DropTarget::TabSlot {
            workspace,
            index: index + usize::from(after),
        });
    }
    None
}

pub(super) fn pane_target(app: &CorvusApp, x: i32, y: i32) -> Option<DropTarget> {
    for (rect, pane) in &app.hit.panes {
        if !rect.contains(x, y) {
            continue;
        }
        let tab = app.workspace.tab_of_pane(*pane)?;
        let rel_x = (x - rect.x) as f32 / rect.width.max(1) as f32;
        let rel_y = (y - rect.y) as f32 / rect.height.max(1) as f32;
        let zone = if rel_x < 0.25 {
            DropZone::Left
        } else if rel_x > 0.75 {
            DropZone::Right
        } else if rel_y < 0.25 {
            DropZone::Top
        } else if rel_y > 0.75 {
            DropZone::Bottom
        } else {
            DropZone::Center
        };
        return Some(DropTarget::Pane {
            tab,
            pane: *pane,
            zone,
        });
    }
    None
}
