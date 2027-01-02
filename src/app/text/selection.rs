// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse selection begin/update/finish over terminal cells.

use std::time::{Duration, Instant};

use corvnox_types::CellPos;

use crate::app::state::CorvusApp;
use crate::model::ids::PaneId;

impl CorvusApp {
    /// Starts a selection (or selects a word on double click) inside `pane`.
    pub fn begin_selection(&mut self, pane: PaneId, x: f64, y: f64) -> bool {
        let Some((row, col)) = self.pane_cell_at(pane, x, y) else {
            return false;
        };
        let now = Instant::now();
        let double = self.text.last_click.is_some_and(|(at, p, r, c)| {
            p == pane
                && r == row
                && c == col
                && now.duration_since(at) <= Duration::from_millis(400)
        });
        self.text.last_click = Some((now, pane, row, col));
        if double
            && let Some((start, end)) = self
                .runtimes
                .get(&pane)
                .and_then(|runtime| runtime.word_bounds(row, col))
        {
            let state = self.pane_text_mut(pane);
            state
                .selection
                .begin(CellPos::new(row as usize, start as usize));
            state
                .selection
                .update(CellPos::new(row as usize, end as usize));
            state.selection.finish();
            self.text.selecting = None;
            self.dirty = true;
            return true;
        }
        let state = self.pane_text_mut(pane);
        state
            .selection
            .begin(CellPos::new(row as usize, col as usize));
        self.text.selecting = Some(pane);
        self.dirty = true;
        true
    }
    /// Extends the active drag selection to the pointer position.
    pub fn update_selection(&mut self, pane: PaneId, x: f64, y: f64) {
        if self.text.selecting != Some(pane) {
            return;
        }
        let Some((row, col)) = self.pane_cell_at(pane, x, y) else {
            return;
        };
        let state = self.pane_text_mut(pane);
        state
            .selection
            .update(CellPos::new(row as usize, col as usize));
        self.dirty = true;
    }

    /// Commits or cancels an in-progress drag selection on release.
    pub fn finish_selection(&mut self) -> bool {
        let Some(pane) = self.text.selecting.take() else {
            return false;
        };
        if let Some(state) = self.text.panes.get_mut(&pane) {
            state.selection.finish();
        }
        self.dirty = true;
        true
    }

    /// Clears the selection on one pane.
    pub fn clear_selection(&mut self, pane: PaneId) {
        if let Some(state) = self.text.panes.get_mut(&pane) {
            state.selection.clear();
            self.dirty = true;
        }
    }

    /// Clears selection state on every pane.
    pub fn clear_all_selections(&mut self) {
        let mut changed = self.text.selecting.take().is_some();
        for state in self.text.panes.values_mut() {
            if state.selection.normalized().is_some() {
                state.selection.clear();
                changed = true;
            }
        }
        if changed {
            self.dirty = true;
        }
    }
}
