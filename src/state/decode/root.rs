// SPDX-License-Identifier: GPL-3.0-or-later

//! Root state validation and workspace assembly.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::sidebar::SidebarModel;
use crate::model::workspace::{MAX_PANES, MAX_TABS, Workspace};

use super::super::error::StateError;
use super::super::model::{PersistedState, STATE_VERSION};
use super::model::RestoredState;

/// Validates and converts persisted state into live models.
pub fn decode(state: PersistedState) -> Result<RestoredState, StateError> {
    if state.version != STATE_VERSION {
        return Err(StateError::Invalid("unsupported state version".into()));
    }
    if state.tabs.len() > MAX_TABS {
        return Err(StateError::Invalid("too many tabs".into()));
    }
    let mut sidebar = SidebarModel {
        visible: state.sidebar_visible,
        ..SidebarModel::default()
    };
    for path in state.favorites.iter().take(64) {
        sidebar.add_favorite(&PathBuf::from(path));
    }
    for path in state.recent.iter().take(64) {
        sidebar.add_recent(&PathBuf::from(path));
    }
    let mut tabs = Vec::new();
    let mut specs = BTreeMap::new();
    let mut seen_panes = BTreeSet::new();
    let mut seen_tabs = BTreeSet::new();
    let mut total_panes = 0usize;
    for persisted in state.tabs {
        if persisted.id == 0 || !seen_tabs.insert(persisted.id) {
            return Err(StateError::Invalid("duplicate or zero tab id".into()));
        }
        let (tab, tab_specs, count) = super::tab::decode_tab(persisted, &mut seen_panes)?;
        total_panes = total_panes.saturating_add(count);
        if total_panes > MAX_PANES {
            return Err(StateError::Invalid("too many panes".into()));
        }
        specs.extend(tab_specs);
        tabs.push(tab);
    }
    let active = state.active_tab.filter(|id| seen_tabs.contains(id));
    let workspace = Workspace::from_parts(tabs, specs, active.map(TabId::new));
    Ok(RestoredState { workspace, sidebar })
}

#[allow(dead_code)]
fn _keep_types(_pane: PaneId, _spec: &PaneSpec) {}
