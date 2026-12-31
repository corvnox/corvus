// SPDX-License-Identifier: GPL-3.0-or-later

//! Window region, split layout and pane grid geometry for the app.

use crate::geometry::Rect;
use crate::model::split::{PaneSlot, SplitLayout, layout_tree};
use crate::ui::layout::{Regions, compute_regions};

use super::state::CorvusApp;

impl CorvusApp {
    /// Top-level chrome regions for the window size.
    #[must_use]
    pub fn regions(&self, width: u32, height: u32) -> Regions {
        let mut ui = self.config.ui.clone();
        ui.sidebar_width = self.sidebar.sidebar_width;
        compute_regions(width, height, self.scale as f32, &ui, self.sidebar.visible)
    }

    /// Scaled pane border width in physical pixels.
    #[must_use]
    pub fn border_px(&self) -> u32 {
        (self.config.ui.border_width as f32 * self.scale as f32)
            .round()
            .max(0.0) as u32
    }

    /// Scaled divider width in physical pixels.
    #[must_use]
    pub fn divider_px(&self) -> u32 {
        (self.config.ui.divider_width as f32 * self.scale as f32)
            .round()
            .max(1.0) as u32
    }

    /// Computes the active tab's split layout (zoom shows only the active pane).
    #[must_use]
    pub fn active_split_layout(&self, area: Rect) -> SplitLayout {
        let Some(tab) = self.workspace.active() else {
            return SplitLayout::default();
        };
        if tab.zoomed {
            return SplitLayout {
                slots: vec![PaneSlot {
                    pane: tab.active_pane,
                    rect: area,
                }],
                dividers: Vec::new(),
            };
        }
        layout_tree(&tab.tree, area, self.divider_px())
    }

    /// Inner rectangle of a pane slot (border inset).
    #[must_use]
    pub fn pane_inner(&self, rect: Rect) -> Rect {
        let border = self.border_px();
        if border > 0 { rect.inset(border) } else { rect }
    }

    /// Grid columns/rows that fit inside `inner` with current cell metrics.
    #[must_use]
    pub fn slot_grid(&self, inner: Rect) -> (u16, u16) {
        let padding = self.metrics.padding().saturating_mul(2);
        let cell_w = self.metrics.cell.cell_width().max(1);
        let cell_h = self.metrics.cell.cell_height().max(1);
        let cols = inner
            .width
            .saturating_sub(padding)
            .checked_div(cell_w)
            .unwrap_or(1)
            .max(1);
        let rows = inner
            .height
            .saturating_sub(padding)
            .checked_div(cell_h)
            .unwrap_or(1)
            .max(1);
        (
            u16::try_from(cols).unwrap_or(u16::MAX).min(500),
            u16::try_from(rows).unwrap_or(u16::MAX).min(500),
        )
    }
}

impl CorvusApp {
    /// Updates stored window size after host resize (physical pixels).
    pub fn note_window_size(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        self.dirty = true;
    }
}
