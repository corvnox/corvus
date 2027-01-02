// SPDX-License-Identifier: GPL-3.0-or-later

//! Cell and scrollbar geometry helpers for text selection and search.

use crate::app::state::CorvusApp;
use crate::geometry::Rect;
use crate::model::ids::PaneId;
use window::config::{ScrollbarConfig, ScrollbarMode};
use window::ui::Scrollbar;

impl CorvusApp {
    fn cell_metrics(&self) -> (u32, u32, u32) {
        (
            self.metrics.cell.cell_width().max(1),
            self.metrics.cell.cell_height().max(1),
            self.metrics.padding(),
        )
    }

    /// Cell coordinate under a physical pointer position inside `pane`.
    #[must_use]
    pub fn pane_cell_at(&self, pane: PaneId, x: f64, y: f64) -> Option<(u16, u16)> {
        let inner = self.pane_inner_hit(pane)?;
        let (cw, ch, pad) = self.cell_metrics();
        let lx = x - f64::from(inner.x) - f64::from(pad);
        let ly = y - f64::from(inner.y) - f64::from(pad);
        if !lx.is_finite() || !ly.is_finite() || lx < 0.0 || ly < 0.0 {
            return None;
        }
        let col = (lx / f64::from(cw)).floor() as i64;
        let row = (ly / f64::from(ch)).floor() as i64;
        let runtime = self.runtimes.get(&pane)?;
        if col < 0 || row < 0 || col >= i64::from(runtime.cols) || row >= i64::from(runtime.rows) {
            return None;
        }
        Some((row as u16, col as u16))
    }

    /// Physical rectangle for one visible cell inside `pane`.
    #[must_use]
    pub fn cell_rect(&self, pane: PaneId, row: u16, col: u16) -> Option<Rect> {
        let inner = self.pane_inner_hit(pane)?;
        let (cw, ch, pad) = self.cell_metrics();
        let x = inner.x as i64 + pad as i64 + i64::from(col) * i64::from(cw);
        let y = inner.y as i64 + pad as i64 + i64::from(row) * i64::from(ch);
        Some(Rect::new(x as i32, y as i32, cw, ch))
    }

    /// Scrollbar geometry for `pane` inside `inner`, using Corvus tokens config.
    #[must_use]
    pub fn scrollbar_for(&self, pane: PaneId, inner: Rect) -> Option<Scrollbar> {
        let runtime = self.runtimes.get(&pane)?;
        let (limit, rows) = runtime.scrollback_metrics()?;
        if limit == 0 || inner.x < 0 || inner.y < 0 {
            return None;
        }
        let cfg = ScrollbarConfig {
            mode: ScrollbarMode::Line,
            ..ScrollbarConfig::default()
        };
        let area =
            window::panes::Rect::new(inner.x as u32, inner.y as u32, inner.width, inner.height);
        Scrollbar::new(area, rows, limit, runtime.scroll_offset, self.scale, &cfg)
    }
}
