// SPDX-License-Identifier: GPL-3.0-or-later

//! Building selection, search and scrollbar paint data from text state.

use crate::app::state::CorvusApp;
use crate::geometry::Rect;
use crate::model::ids::PaneId;
use crate::model::split::SplitLayout;
use crate::ui::model::{ScrollbarView, TextOverlay};

use super::text_search;

pub(super) fn text_overlay(app: &CorvusApp, layout: &SplitLayout) -> TextOverlay {
    let mut overlay = TextOverlay::default();
    for slot in &layout.slots {
        let pane = slot.pane;
        let inner = app.pane_inner(slot.rect);
        if let Some(bar) = app.scrollbar_for(pane, inner) {
            overlay.scrollbars.push(ScrollbarView {
                geometry: bar,
                dragging: app.text.scrollbar.is_some_and(|(p, _)| p == pane),
            });
        }
        let Some(state) = app.text.panes.get(&pane) else {
            continue;
        };
        if let Some((start, end)) = state.selection.normalized() {
            collect_span(app, pane, start, end, &mut overlay.selection);
        }
        if state.search_open {
            text_search::bind_search(app, pane, inner, state, &mut overlay);
        }
        if state.copy_mode.is_active() {
            let cursor = state.copy_mode.cursor();
            overlay.copy_cursor = app.cell_rect(pane, cursor.row, cursor.col);
            overlay.copy_pane = Some(inner);
        }
    }
    overlay
}

pub(super) fn collect_span(
    app: &CorvusApp,
    pane: PaneId,
    start: corvnox_types::CellPos,
    end: corvnox_types::CellPos,
    out: &mut Vec<Rect>,
) {
    let max_col = app
        .runtimes
        .get(&pane)
        .map(|rt| rt.cols.saturating_sub(1))
        .unwrap_or(0);
    for row in start.row..=end.row {
        let first = if row == start.row { start.col } else { 0 };
        let last = if row == end.row {
            (end.col as u16).min(max_col)
        } else {
            max_col
        };
        let Some(a) = app.cell_rect(pane, row as u16, first as u16) else {
            continue;
        };
        let Some(b) = app.cell_rect(pane, row as u16, last) else {
            continue;
        };
        let width = b.right().saturating_sub(a.x).max(0) as u32;
        out.push(Rect::new(a.x, a.y, width, a.height));
    }
}
