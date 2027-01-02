// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared accessors for per-pane text state.

use crate::app::state::CorvusApp;
use crate::geometry::Rect;
use crate::model::ids::PaneId;

use super::PaneText;

impl CorvusApp {
    /// Per-pane text state, created lazily.
    pub fn pane_text_mut(&mut self, pane: PaneId) -> &mut PaneText {
        self.text.panes.entry(pane).or_default()
    }

    /// Read-only per-pane text state.
    #[must_use]
    pub fn pane_text(&self, pane: PaneId) -> Option<&PaneText> {
        self.text.panes.get(&pane)
    }

    /// Active pane in the active workspace tab.
    #[must_use]
    pub fn active_text_pane(&self) -> Option<PaneId> {
        self.workspace.active().map(|tab| tab.active_pane)
    }

    /// Pane with an open inline search overlay.
    #[must_use]
    pub fn search_pane(&self) -> Option<PaneId> {
        self.text
            .panes
            .iter()
            .find(|(_, state)| state.search_open)
            .map(|(pane, _)| *pane)
    }

    /// Pane currently in keyboard copy mode.
    #[must_use]
    pub fn copy_mode_pane(&self) -> Option<PaneId> {
        self.text
            .panes
            .iter()
            .find(|(_, state)| state.copy_mode.is_active())
            .map(|(pane, _)| *pane)
    }

    /// Inner pane rectangle from the last painted hit map.
    #[must_use]
    pub fn pane_inner_hit(&self, pane: PaneId) -> Option<Rect> {
        let outer = self
            .hit
            .panes
            .iter()
            .find(|(_, id)| *id == pane)
            .map(|(rect, _)| *rect)?;
        Some(self.pane_inner(outer))
    }
}
