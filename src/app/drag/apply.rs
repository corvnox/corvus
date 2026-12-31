// SPDX-License-Identifier: GPL-3.0-or-later

//! Applying validated drop targets to workspace/tab/split state.

mod sources;
mod workspace_tab;

use crate::app::state::CorvusApp;
use crate::model::split::Axis;

use super::model::{DragSource, DropTarget, DropZone};

pub(crate) fn apply_drop(app: &mut CorvusApp, source: &DragSource, target: DropTarget) -> bool {
    let changed = match source {
        DragSource::Workspace(id) => workspace_tab::reorder_workspace(app, *id, target),
        DragSource::Tab { workspace, tab } => {
            workspace_tab::apply_tab(app, *workspace, *tab, target)
        }
        DragSource::Folder(path) => sources::apply_folder(app, path, target),
        DragSource::Ssh(name) => sources::apply_ssh(app, name, target),
        DragSource::Profile(index) => sources::apply_profile(app, *index, target),
    };
    if changed {
        app.dirty = true;
        app.persist();
    }
    changed
}

fn axis_for(zone: DropZone) -> (Axis, bool) {
    match zone {
        DropZone::Left => (Axis::Columns, true),
        DropZone::Right => (Axis::Columns, false),
        DropZone::Top => (Axis::Rows, true),
        DropZone::Bottom | DropZone::Center => (Axis::Rows, false),
    }
}
