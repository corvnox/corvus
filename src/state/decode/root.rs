// SPDX-License-Identifier: GPL-3.0-or-later

//! Root state validation and workspace hierarchy assembly.

use std::collections::{BTreeMap, BTreeSet};

use super::super::error::StateError;
use super::super::model::{PersistedState, PersistedWorkspace, STATE_VERSION};
use super::model::RestoredState;
use crate::model::ids::WorkspaceId;
use crate::model::workspace::{MAX_PANES, MAX_TABS, MAX_WORKSPACES, Workspace};

/// Validates and converts persisted state into live models.
pub fn decode(state: PersistedState) -> Result<RestoredState, StateError> {
    let legacy = state.version == 1;
    if state.version != STATE_VERSION && !legacy {
        return Err(StateError::Invalid("unsupported state version".into()));
    }
    let workspaces = if legacy {
        if !state.workspaces.is_empty() {
            return Err(StateError::Invalid("legacy state has workspaces".into()));
        }
        let mut flat = vec![PersistedWorkspace {
            id: 1,
            title: "Workspace 1".into(),
            accent: None,
            active_tab: None,
            tabs: state.tabs,
        }];
        if let Some(first) = flat.first_mut() {
            first.active_tab = state
                .active_workspace
                .or_else(|| first.tabs.first().map(|tab| tab.id));
        }
        flat
    } else {
        if !state.tabs.is_empty() {
            return Err(StateError::Invalid("legacy tabs in current state".into()));
        }
        state.workspaces
    };
    if workspaces.len() > MAX_WORKSPACES {
        return Err(StateError::Invalid("too many workspaces".into()));
    }
    let mut spaces = Vec::new();
    let mut specs = BTreeMap::new();
    let mut seen_spaces = BTreeSet::new();
    let mut seen_tabs = BTreeSet::new();
    let mut seen_panes = BTreeSet::new();
    let mut total_tabs = 0usize;
    let mut total_panes = 0usize;
    for persisted in workspaces {
        let (space, count, tab_ids) = super::workspace::decode_space(
            persisted,
            &mut seen_spaces,
            &mut seen_tabs,
            &mut seen_panes,
            &mut specs,
        )?;
        total_tabs = total_tabs.saturating_add(space.tabs.len());
        if total_tabs > MAX_TABS {
            return Err(StateError::Invalid("too many tabs".into()));
        }
        total_panes = total_panes.saturating_add(count);
        if total_panes > MAX_PANES {
            return Err(StateError::Invalid("too many panes".into()));
        }
        let _ = tab_ids;
        spaces.push(space);
    }
    let active = state
        .active_workspace
        .filter(|id| seen_spaces.contains(id))
        .or_else(|| spaces.first().map(|space| space.id.get()));
    let workspace = Workspace::from_parts(spaces, specs, active.map(WorkspaceId::new));
    let seen_spaces: std::collections::HashSet<u32> = seen_spaces.into_iter().collect();
    let window_size = super::window::decode_window(state.window_width, state.window_height)?;
    let sidebar = super::sidebar::decode_sidebar(
        state.sidebar_visible,
        state.sidebar_width,
        &state.collapsed_workspaces,
        &state.favorites,
        &state.recent,
        &seen_spaces,
    )?;
    let layouts = super::layouts::decode_layouts(&state.layouts, &seen_spaces)?;
    let recent_actions = super::extras::decode_recent(state.recent_actions);
    let window_pos = super::extras::decode_window_pos(state.window_x, state.window_y)?;
    let default_layout = super::extras::decode_default_layout(state.default_layout);
    Ok(RestoredState {
        workspace,
        sidebar,
        window_size,
        layouts,
        recent_actions,
        window_pos,
        default_layout,
        welcome_seen: state.welcome_seen,
    })
}
