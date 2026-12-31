// SPDX-License-Identifier: GPL-3.0-or-later

//! Folder, SSH and profile drops onto workspaces, tabs and pane zones.

use crate::app::state::CorvusApp;
use crate::app::tabs::spec_for_profile;

use super::super::model::{DropTarget, DropZone};
use super::axis_for;

pub(super) fn apply_folder(
    app: &mut CorvusApp,
    path: &std::path::Path,
    target: DropTarget,
) -> bool {
    match target {
        DropTarget::WorkspaceSlot { workspace, .. } | DropTarget::Sidebar { workspace } => {
            app.open_folder_in_workspace(workspace, path)
        }
        DropTarget::Pane { tab, pane, zone } if zone != DropZone::Center => {
            let (axis, first) = axis_for(zone);
            app.open_folder_in_split(tab, pane, axis, path, first)
        }
        DropTarget::Pane {
            tab,
            zone: DropZone::Center,
            ..
        } => app
            .workspace
            .space_of_tab(tab)
            .is_some_and(|workspace| app.open_folder_in_workspace(workspace, path)),
        DropTarget::Pane { .. } => false,
        DropTarget::TabSlot { .. } => false,
    }
}

pub(super) fn apply_ssh(app: &mut CorvusApp, name: &str, target: DropTarget) -> bool {
    match target {
        DropTarget::WorkspaceSlot { workspace, .. } | DropTarget::Sidebar { workspace } => {
            app.open_ssh_pending_in_workspace(workspace, name)
        }
        DropTarget::Pane { tab, pane, zone } if zone != DropZone::Center => {
            let (axis, first) = axis_for(zone);
            app.open_ssh_pending_in_split(tab, pane, axis, name, first)
        }
        DropTarget::Pane {
            tab,
            zone: DropZone::Center,
            ..
        } => app
            .workspace
            .space_of_tab(tab)
            .is_some_and(|workspace| app.open_ssh_pending_in_workspace(workspace, name)),
        DropTarget::Pane { .. } => false,
        DropTarget::TabSlot { .. } => false,
    }
}

pub(super) fn apply_profile(app: &mut CorvusApp, index: usize, target: DropTarget) -> bool {
    let Some(profile) = app.profiles.get(index).cloned() else {
        return false;
    };
    let spec = spec_for_profile(&profile);
    let title = profile.name.clone();
    match target {
        DropTarget::WorkspaceSlot { workspace, .. } | DropTarget::Sidebar { workspace } => {
            app.open_spec_in_workspace(workspace, spec, &title, None, false)
        }
        DropTarget::Pane { tab, pane, zone } => match zone {
            DropZone::Center => app.workspace.space_of_tab(tab).is_some_and(|workspace| {
                app.open_spec_in_workspace(workspace, spec.clone(), &title, None, false)
            }),
            zone => {
                let (axis, first) = axis_for(zone);
                app.open_spec_in_split(tab, pane, axis, spec, first, false)
            }
        },
        DropTarget::TabSlot { .. } => false,
    }
}
