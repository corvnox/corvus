// SPDX-License-Identifier: GPL-3.0-or-later

//! Host cursor icon mapping for drag, divider and chrome affordances.

use winit::window::CursorIcon;

use crate::app::{CorvusApp, DragState};
use crate::model::split::Axis;

/// Computes the cursor icon for the current app interaction state.
#[must_use]
pub fn cursor_for(app: &CorvusApp) -> CursorIcon {
    if app.chrome_drag.as_ref().is_some_and(|drag| drag.active) {
        return CursorIcon::Grabbing;
    }
    if let Some(DragState::Divider { axis, .. }) = app.drag {
        return axis_cursor(axis);
    }
    if matches!(app.drag, Some(DragState::Sidebar { .. })) || app.hover.sidebar_resize {
        return CursorIcon::EwResize;
    }
    if let Some(split) = app.hover.divider
        && let Some(hit) = app.hit.dividers.iter().find(|d| d.split == split)
    {
        return axis_cursor(hit.axis);
    }
    if app.chrome_drag.is_some()
        || app.hover.workspace.is_some()
        || app.hover.tab.is_some()
        || app.hover_sidebar.is_some()
    {
        return CursorIcon::Grab;
    }
    if app.hover.button.is_some() {
        return CursorIcon::Pointer;
    }
    CursorIcon::Default
}

fn axis_cursor(axis: Axis) -> CursorIcon {
    match axis {
        Axis::Columns => CursorIcon::EwResize,
        Axis::Rows => CursorIcon::NsResize,
    }
}
