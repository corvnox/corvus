// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding one persisted workspace and its terminal tabs.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::ids::{PaneId, TabId, WorkspaceId};
use crate::model::pane::PaneSpec;
use crate::model::workspace::{MAX_PANES, Space};

use super::super::error::StateError;
use super::super::model::PersistedWorkspace;

pub(super) fn decode_space(
    persisted: PersistedWorkspace,
    seen_spaces: &mut BTreeSet<u32>,
    seen_tabs: &mut BTreeSet<u32>,
    seen_panes: &mut BTreeSet<u32>,
    specs: &mut BTreeMap<PaneId, PaneSpec>,
) -> Result<(Space, usize, Vec<u32>), StateError> {
    if persisted.id == 0 || !seen_spaces.insert(persisted.id) {
        return Err(StateError::Invalid("duplicate or zero workspace id".into()));
    }
    let mut space = Space::new(
        WorkspaceId::new(persisted.id),
        &persisted.title,
        persisted.accent,
    );
    let mut tab_ids = Vec::new();
    let mut total_panes = 0usize;
    for persisted_tab in persisted.tabs {
        let (tab, tab_specs, count) = super::tab::decode_tab(persisted_tab, seen_tabs, seen_panes)?;
        total_panes = total_panes.saturating_add(count);
        if total_panes > MAX_PANES {
            return Err(StateError::Invalid("too many panes".into()));
        }
        tab_ids.push(tab.id.get());
        specs.extend(tab_specs);
        space.tabs.push(tab);
    }
    if let Some(active) = persisted.active_tab {
        if !tab_ids.contains(&active) {
            return Err(StateError::Invalid(
                "active tab not found in workspace".into(),
            ));
        }
        space.active_tab = Some(TabId::new(active));
    }
    Ok((space, total_panes, tab_ids))
}
