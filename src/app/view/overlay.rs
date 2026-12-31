// SPDX-License-Identifier: GPL-3.0-or-later

//! Computing the painted drop target overlay from active drag state.

use crate::app::drag::{DragSource, DropTarget};
use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::model::{DragOverlay, DragOverlayKind};

use super::overlay_zone::pane_zone;

use super::super::state::CorvusApp;

pub(super) fn drag_overlay(app: &CorvusApp) -> Option<DragOverlay> {
    let drag = app.chrome_drag.as_ref()?;
    if !drag.active {
        return None;
    }
    let target = drag.target?;
    let (rect, kind) = match target {
        DropTarget::WorkspaceSlot { workspace, index } => {
            let hit = app
                .hit
                .workspaces
                .iter()
                .find(|hit| hit.workspace == workspace)?;
            if matches!(drag.source, DragSource::Workspace(_)) {
                let slot = app
                    .workspace
                    .spaces
                    .iter()
                    .position(|space| space.id == workspace)?;
                let x = if index > slot {
                    hit.rect.right()
                } else {
                    hit.rect.x
                };
                let y = hit.rect.y + 3;
                let h = hit.rect.height.saturating_sub(6);
                (Rect::new(x - 1, y, 2, h), DragOverlayKind::InsertVertical)
            } else {
                (hit.rect, DragOverlayKind::Highlight)
            }
        }
        DropTarget::TabSlot { workspace, index } => {
            if app.workspace.active_space != Some(workspace) {
                return None;
            }
            let first = app.hit.tabs.first()?;
            let x = if index >= app.hit.tabs.len() {
                app.hit.tabs.last()?.rect.right()
            } else {
                app.hit.tabs.get(index)?.rect.x
            };
            let height = first.rect.height.saturating_sub(4);
            (
                Rect::new(x - 1, first.rect.y + 2, 2, height),
                DragOverlayKind::InsertVertical,
            )
        }
        DropTarget::Sidebar { workspace } => {
            let (rect, _) = app.hit.sidebar_items.iter().find(|(_, item)| match item {
                SidebarItem::Workspace(id)
                | SidebarItem::WorkspaceToggle(id)
                | SidebarItem::WorkspaceNewTerminal(id) => *id == workspace,
                SidebarItem::Terminal { workspace: w, .. } => *w == workspace,
                _ => false,
            })?;
            (*rect, DragOverlayKind::Highlight)
        }
        DropTarget::Pane { tab, pane, zone } => {
            if app.workspace.active_tab_id() != Some(tab) {
                return None;
            }
            let (rect, _) = app.hit.panes.iter().find(|(_, id)| *id == pane)?;
            pane_zone(*rect, zone)
        }
    };
    Some(DragOverlay {
        rect,
        kind,
        pointer: Some((app.pointer.0 as i32, app.pointer.1 as i32)),
        label: super::overlay_label::drag_label(app, &drag.source),
    })
}
