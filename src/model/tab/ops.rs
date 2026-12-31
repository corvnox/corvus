// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab mutations for panes, focus, zoom and terminal-driven metadata.

use crate::model::ids::PaneId;
use crate::model::sanitize::sanitize_text;
use crate::model::split::{Axis, SplitError};

use super::item::{MAX_TITLE_CHARS, Tab};

impl Tab {
    /// Splits the focused or targeted pane with a new pane.
    pub fn split(
        &mut self,
        target: PaneId,
        axis: Axis,
        new_pane: PaneId,
        max_panes: usize,
    ) -> Result<(), SplitError> {
        self.tree.split_pane(target, axis, new_pane, max_panes)?;
        self.active_pane = new_pane;
        self.zoomed = false;
        Ok(())
    }

    /// Splits a target pane with an existing pane identifier.
    pub fn split_with(
        &mut self,
        target: PaneId,
        axis: Axis,
        pane: PaneId,
        max_panes: usize,
        new_first: bool,
    ) -> Result<(), SplitError> {
        self.tree
            .split_pane_with(target, axis, pane, max_panes, new_first)?;
        self.active_pane = pane;
        self.zoomed = false;
        Ok(())
    }

    /// Closes a pane, selecting a neighbour when the active one closes.
    pub fn close_pane(&mut self, pane: PaneId) -> Result<(), SplitError> {
        self.tree.remove_pane(pane)?;
        let leaves = self.tree.leaves();
        if !leaves.contains(&self.active_pane) {
            self.active_pane = leaves.last().copied().unwrap_or(pane);
        }
        if self.zoomed && self.active_pane != pane {
            self.zoomed = false;
        }
        Ok(())
    }

    /// Focuses an existing pane and clears attention.
    pub fn focus_pane(&mut self, pane: PaneId) -> bool {
        if self.tree.contains(pane) {
            self.active_pane = pane;
            self.attention = false;
            true
        } else {
            false
        }
    }

    /// Moves focus to the next leaf pane, wrapping around.
    pub fn focus_next_pane(&mut self, backwards: bool) {
        let leaves = self.tree.leaves();
        if leaves.len() < 2 {
            return;
        }
        let index = leaves
            .iter()
            .position(|pane| *pane == self.active_pane)
            .unwrap_or(0);
        let next = if backwards {
            (index + leaves.len() - 1) % leaves.len()
        } else {
            (index + 1) % leaves.len()
        };
        self.active_pane = leaves[next];
    }

    /// Updates the title from sanitized terminal title escapes.
    pub fn set_terminal_title(&mut self, raw: &str) {
        if let Some(clean) = sanitize_text(raw, MAX_TITLE_CHARS) {
            self.title = clean;
        }
    }

    /// Sets progress from OSC 9;4 state/percent pairs.
    pub fn set_progress(&mut self, state: u8, percent: Option<u8>) {
        self.progress = match (state, percent) {
            (1 | 3, Some(value)) => Some(value.min(100)),
            (2, _) => Some(100),
            _ => None,
        };
    }
}
