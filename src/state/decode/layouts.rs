// SPDX-License-Identifier: GPL-3.0-or-later

//! Validating saved layout DTOs from untrusted state.

use std::collections::{BTreeSet, HashSet};

use crate::model::workspace::{MAX_PANES, MAX_TABS};

use super::super::error::StateError;
use super::super::model::PersistedLayout;

pub(super) fn decode_layouts(
    layouts: &[PersistedLayout],
    seen_spaces: &HashSet<u32>,
) -> Result<Vec<PersistedLayout>, StateError> {
    if layouts.len() > 16 {
        return Err(StateError::Invalid("too many layouts".into()));
    }
    let mut out = Vec::new();
    for layout in layouts {
        let name = layout.name.trim();
        if name.is_empty()
            || layout.name.chars().count() > 64
            || layout.name.chars().any(char::is_control)
        {
            return Err(StateError::Invalid("invalid layout name".into()));
        }
        if layout
            .workspace
            .is_some_and(|id| !seen_spaces.contains(&id))
        {
            return Err(StateError::Invalid("layout workspace not found".into()));
        }
        if layout.tabs.len() > MAX_TABS {
            return Err(StateError::Invalid("too many layout tabs".into()));
        }
        let mut seen_tabs = BTreeSet::new();
        let mut seen_panes = BTreeSet::new();
        let mut panes = 0usize;
        for tab in &layout.tabs {
            let (_, _, count) =
                super::tab::decode_tab(tab.clone(), &mut seen_tabs, &mut seen_panes)?;
            panes = panes.saturating_add(count);
            if panes > MAX_PANES {
                return Err(StateError::Invalid("too many layout panes".into()));
            }
        }
        out.push(layout.clone());
    }
    Ok(out)
}
