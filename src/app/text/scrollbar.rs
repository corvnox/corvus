// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane scrollbar pointer interaction using `window`'s scrollbar geometry.

use crate::app::state::CorvusApp;
use crate::model::ids::PaneId;

impl CorvusApp {
    /// Starts a scrollbar drag/jump when the press lands on `pane`'s bar.
    pub fn scrollbar_press(&mut self, pane: PaneId, x: f64, y: f64) -> bool {
        let Some(inner) = self.pane_inner_hit(pane) else {
            return false;
        };
        let Some(bar) = self.scrollbar_for(pane, inner) else {
            return false;
        };
        let Some((grab, jump)) = bar.begin_drag(x, y) else {
            return false;
        };
        self.text.scrollbar = Some((pane, grab));
        if let Some(offset) = jump {
            self.set_pane_scroll(pane, offset);
        }
        self.dirty = true;
        true
    }

    /// Maps an active scrollbar drag to a scrollback offset.
    pub fn scrollbar_drag(&mut self, x: f64, y: f64) {
        let _ = x;
        let Some((pane, grab)) = self.text.scrollbar else {
            return;
        };
        let Some(inner) = self.pane_inner_hit(pane) else {
            return;
        };
        let Some(bar) = self.scrollbar_for(pane, inner) else {
            return;
        };
        if let Some(offset) = bar.offset_at(y, grab) {
            self.set_pane_scroll(pane, offset);
        }
    }

    /// Ends an active scrollbar drag.
    pub fn scrollbar_release(&mut self) -> bool {
        self.text.scrollbar.take().is_some()
    }

    fn set_pane_scroll(&mut self, pane: PaneId, offset: usize) {
        if let Some(runtime) = self.runtimes.get_mut(&pane)
            && runtime.scroll_offset != offset
        {
            runtime.scroll_offset = offset;
            runtime.surface_dirty = true;
            self.dirty = true;
        }
    }
}
