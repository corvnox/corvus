// SPDX-License-Identifier: GPL-3.0-or-later

//! Localized drag ghost labels for drag sources.

use crate::app::drag::DragSource;
use crate::app::state::CorvusApp;

pub(super) fn drag_label(app: &CorvusApp, source: &DragSource) -> String {
    let raw = match source {
        DragSource::Workspace(id) => app
            .workspace
            .space(*id)
            .map(|space| space.title.clone())
            .unwrap_or_default(),
        DragSource::Tab { tab, .. } => app
            .workspace
            .tab(*tab)
            .map(|tab| tab.title.clone())
            .unwrap_or_default(),
        DragSource::Folder(path) => path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_owned(),
        DragSource::Ssh(name) => app
            .ssh
            .find(name)
            .map(|view| view.label().to_owned())
            .unwrap_or_else(|| name.clone()),
        DragSource::Profile(index) => app
            .profiles
            .get(*index)
            .map(|profile| profile.name.clone())
            .unwrap_or_default(),
    };
    crate::model::sanitize::sanitize_text(&raw, 48).unwrap_or_default()
}
