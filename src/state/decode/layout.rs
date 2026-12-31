// SPDX-License-Identifier: GPL-3.0-or-later

//! Decoding saved layout tabs into live tabs and pane specs.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::ids::PaneId;
use crate::model::pane::PaneSpec;
use crate::model::tab::Tab;
use crate::model::workspace::MAX_PANES;

use super::super::error::StateError;
use super::super::model::PersistedTab;

/// Validates and decodes saved layout tabs into live tabs and specs.
pub fn decode_layout_tabs(
    tabs: Vec<PersistedTab>,
) -> Result<(Vec<Tab>, BTreeMap<PaneId, PaneSpec>), StateError> {
    let mut tab_ids = BTreeSet::new();
    let mut pane_ids = BTreeSet::new();
    let mut live = Vec::new();
    let mut specs = BTreeMap::new();
    let mut total_panes = 0usize;
    for persisted in tabs {
        let (tab, tab_specs, count) =
            super::tab::decode_tab(persisted, &mut tab_ids, &mut pane_ids)?;
        total_panes = total_panes.saturating_add(count);
        if total_panes > MAX_PANES || live.len() >= crate::model::workspace::MAX_TABS {
            return Err(StateError::Invalid("layout exceeds limits".into()));
        }
        specs.extend(tab_specs);
        live.push(tab);
    }
    Ok((live, specs))
}
