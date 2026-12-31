// SPDX-License-Identifier: GPL-3.0-or-later

//! Computing drop targets under the pointer for each drag source.

use super::model::{DragSource, DropTarget};
use super::targets;
use crate::app::state::CorvusApp;

/// Updates an active drag candidate from the current pointer position.
pub fn update_drag(app: &mut CorvusApp, x: f64, y: f64) {
    let Some(drag) = app.chrome_drag.as_mut() else {
        return;
    };
    let xi = x as i32;
    let yi = y as i32;
    if !drag.active {
        let dx = xi.saturating_sub(drag.start.0).abs();
        let dy = yi.saturating_sub(drag.start.1).abs();
        if dx.max(dy) < 4 {
            return;
        }
        drag.active = true;
    }
    let source = drag.source.clone();
    let target = compute(app, &source, xi, yi);
    if app
        .chrome_drag
        .as_ref()
        .is_some_and(|drag| drag.target != target)
    {
        if let Some(drag) = app.chrome_drag.as_mut() {
            drag.target = target;
        }
        app.dirty = true;
    }
}

fn compute(app: &CorvusApp, source: &DragSource, x: i32, y: i32) -> Option<DropTarget> {
    if let Some(target) = targets::sidebar_target(app, x, y) {
        return compatible(source, target);
    }
    if let Some(target) = targets::workspace_target(app, x, y) {
        return compatible(source, target);
    }
    if let Some(target) = targets::tab_target(app, source, x, y) {
        return compatible(source, target);
    }
    if let Some(target) = targets::pane_target(app, x, y) {
        return compatible(source, target);
    }
    None
}

fn compatible(source: &DragSource, target: DropTarget) -> Option<DropTarget> {
    match (source, target) {
        (DragSource::Workspace(_), DropTarget::WorkspaceSlot { .. }) => Some(target),
        (DragSource::Workspace(_), _) => None,
        (DragSource::Tab { .. }, DropTarget::TabSlot { .. })
        | (DragSource::Tab { .. }, DropTarget::WorkspaceSlot { .. })
        | (DragSource::Tab { .. }, DropTarget::Sidebar { .. })
        | (DragSource::Tab { .. }, DropTarget::Pane { .. }) => Some(target),
        (_, DropTarget::WorkspaceSlot { .. })
        | (_, DropTarget::Sidebar { .. })
        | (_, DropTarget::Pane { .. }) => Some(target),
        (_, DropTarget::TabSlot { .. }) => None,
    }
}
