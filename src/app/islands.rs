// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounded floating pane island geometry (gaps, radius and inner insets).

use crate::geometry::Rect;
use crate::model::split::{PaneSlot, SplitLayout, layout_tree};

use super::state::CorvusApp;

impl CorvusApp {
    /// Physical gap between pane islands (0 when disabled).
    #[must_use]
    pub fn island_gap_px(&self) -> u32 {
        if !self.config.ui.pane_islands {
            return 0;
        }
        (self.config.ui.pane_gap as f32 * self.scale as f32)
            .round()
            .max(0.0) as u32
    }

    /// Physical pane island corner radius (0 when disabled).
    #[must_use]
    pub fn pane_radius_px(&self) -> u32 {
        if !self.config.ui.pane_islands {
            return 0;
        }
        (self.config.ui.pane_radius as f32 * self.scale as f32)
            .round()
            .max(0.0) as u32
    }

    /// Physical gap reserved between split children (islands or flat dividers).
    #[must_use]
    pub fn split_gap_px(&self) -> u32 {
        if self.config.ui.pane_islands {
            self.island_gap_px().max(self.divider_px()).max(2)
        } else {
            self.divider_px()
        }
    }

    fn island_area(&self, area: Rect) -> Rect {
        let gap = self.island_gap_px();
        if gap == 0 || area.is_empty() {
            return area;
        }
        let inset = gap.min(area.width / 4).min(area.height / 4);
        area.inset(inset)
    }

    /// Computes the active tab's split layout (zoom shows only the active pane).
    #[must_use]
    pub fn active_split_layout(&self, area: Rect) -> SplitLayout {
        let Some(tab) = self.workspace.active() else {
            return SplitLayout::default();
        };
        let area = self.island_area(area);
        if tab.zoomed {
            return SplitLayout {
                slots: vec![PaneSlot {
                    pane: tab.active_pane,
                    rect: area,
                }],
                dividers: Vec::new(),
            };
        }
        layout_tree(&tab.tree, area, self.split_gap_px())
    }

    /// Inner rectangle of a pane slot (border + island corner padding inset).
    #[must_use]
    pub fn pane_inner(&self, rect: Rect) -> Rect {
        let border = self.border_px();
        if self.config.ui.pane_islands {
            let radius = self.pane_radius_px();
            let corner_pad = ((radius as f64 * 0.30).ceil() as u32).max(2);
            let inset = border.saturating_add(corner_pad);
            return rect.inset(inset);
        }
        if border > 0 { rect.inset(border) } else { rect }
    }
}
