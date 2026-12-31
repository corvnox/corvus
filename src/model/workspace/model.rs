// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace hierarchy: named workspaces containing terminal tabs and splits.

use std::collections::BTreeMap;

use crate::model::ids::{PaneId, TabId, WorkspaceId};
use crate::model::pane::PaneSpec;

use super::space::Space;

/// Maximum workspaces accepted in the app.
pub const MAX_WORKSPACES: usize = 16;
/// Maximum terminal tabs accepted across workspaces.
pub const MAX_TABS: usize = 64;
/// Maximum panes accepted across all tabs.
pub const MAX_PANES: usize = 128;

/// Complete workspace/terminal/split model without runtime PTY state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workspace {
    /// Ordered top-level workspaces.
    pub spaces: Vec<Space>,
    /// Currently active workspace identifier.
    pub active_space: Option<WorkspaceId>,
    /// Pane specifications keyed by pane identifier.
    pub specs: BTreeMap<PaneId, PaneSpec>,
    pub(super) next_space: u32,
    pub(super) next_tab: u32,
    pub(super) next_pane: u32,
}

impl Workspace {
    /// Creates an empty workspace collection.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebuilds the hierarchy from validated persisted parts.
    #[must_use]
    pub fn from_parts(
        spaces: Vec<Space>,
        specs: BTreeMap<PaneId, PaneSpec>,
        active_space: Option<WorkspaceId>,
    ) -> Self {
        let next_space = spaces
            .iter()
            .map(|space| space.id.get())
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(1);
        let next_tab = spaces
            .iter()
            .flat_map(|space| space.tabs.iter())
            .map(|tab| tab.id.get())
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(1);
        let next_pane = specs
            .keys()
            .map(|pane| pane.get())
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(1);
        Self {
            spaces,
            active_space,
            specs,
            next_space,
            next_tab,
            next_pane,
        }
    }

    pub(super) fn allocate_space(&mut self) -> WorkspaceId {
        let raw = self.next_space.max(1);
        self.next_space = raw.saturating_add(1).max(1);
        WorkspaceId::new(raw)
    }

    pub(super) fn allocate_tab(&mut self) -> TabId {
        let raw = self.next_tab.max(1);
        self.next_tab = raw.saturating_add(1).max(1);
        TabId::new(raw)
    }

    pub(super) fn allocate_pane(&mut self) -> PaneId {
        let raw = self.next_pane.max(1);
        self.next_pane = raw.saturating_add(1).max(1);
        PaneId::new(raw)
    }
}
