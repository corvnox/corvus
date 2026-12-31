// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding and validating persisted sidebar visibility, folders and tree state.

use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

use crate::model::ids::WorkspaceId;
use crate::model::sidebar::{
    DEFAULT_SIDEBAR_WIDTH, MAX_COLLAPSED_WORKSPACES, MAX_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH,
    SidebarModel,
};
use crate::model::workspace::MAX_WORKSPACES;

use super::super::error::StateError;

#[allow(clippy::too_many_arguments)]
pub(super) fn decode_sidebar(
    visible: bool,
    width: Option<u32>,
    collapsed_ids: &[u32],
    favorites: &[String],
    recent: &[String],
    seen_spaces: &HashSet<u32>,
) -> Result<SidebarModel, StateError> {
    let width = width.unwrap_or(DEFAULT_SIDEBAR_WIDTH);
    if !(MIN_SIDEBAR_WIDTH..=MAX_SIDEBAR_WIDTH).contains(&width) {
        return Err(StateError::Invalid("invalid sidebar width".into()));
    }
    if collapsed_ids.len() > MAX_WORKSPACES || collapsed_ids.len() > MAX_COLLAPSED_WORKSPACES {
        return Err(StateError::Invalid("too many collapsed workspaces".into()));
    }
    let mut collapsed = BTreeSet::new();
    for raw in collapsed_ids {
        if *raw == 0 || !collapsed.insert(WorkspaceId::new(*raw)) {
            return Err(StateError::Invalid(
                "duplicate or zero collapsed workspace".into(),
            ));
        }
        if !seen_spaces.contains(raw) {
            collapsed.remove(&WorkspaceId::new(*raw));
        }
    }
    let mut sidebar = SidebarModel {
        visible,
        sidebar_width: width,
        collapsed_workspaces: collapsed,
        ..SidebarModel::default()
    };
    for path in favorites.iter().take(64) {
        sidebar.add_favorite(&PathBuf::from(path));
    }
    for path in recent.iter().take(64) {
        sidebar.add_recent(&PathBuf::from(path));
    }
    Ok(sidebar)
}
