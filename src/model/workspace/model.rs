// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace model: tabs, pane specs, active selection and identifier space.

use std::collections::BTreeMap;

use crate::model::ids::{PaneId, TabId};
use crate::model::pane::PaneSpec;
use crate::model::tab::Tab;

/// Maximum tabs accepted in a workspace.
pub const MAX_TABS: usize = 64;
/// Maximum panes accepted across all tabs.
pub const MAX_PANES: usize = 128;

/// Complete tab/split workspace model without runtime PTY state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workspace {
    /// Ordered tabs in the top tab strip.
    pub tabs: Vec<Tab>,
    /// Currently active tab identifier.
    pub active_tab: Option<TabId>,
    /// Pane specifications keyed by pane identifier.
    pub specs: BTreeMap<PaneId, PaneSpec>,
    pub(super) next_tab: u32,
    pub(super) next_pane: u32,
}

impl Workspace {
    /// Creates an empty workspace.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebuilds a workspace from validated persisted parts.
    #[must_use]
    pub fn from_parts(
        tabs: Vec<Tab>,
        specs: BTreeMap<PaneId, PaneSpec>,
        active_tab: Option<TabId>,
    ) -> Self {
        let next_tab = tabs
            .iter()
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
            tabs,
            active_tab,
            specs,
            next_tab,
            next_pane,
        }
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
