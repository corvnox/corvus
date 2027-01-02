// SPDX-License-Identifier: GPL-3.0-or-later

//! Collecting painted pixel counts and hit counts for smoke verification.

use window::ui::Canvas;

use crate::app::state::CorvusApp;
use crate::geometry::Rect;
use crate::ui::hit::HitMap;

use super::report::{SmokeReport, count_alpha};
use super::rows::sidebar_rows;

pub(super) fn collect(app: &CorvusApp, canvas: &Canvas, hit: &HitMap) -> (SmokeReport, usize) {
    let regions = app.regions(canvas.width(), canvas.height());
    let border_pixels: usize = hit
        .panes
        .iter()
        .map(|(rect, _)| count_alpha(canvas, *rect))
        .sum();
    let sum =
        |rects: &[Rect]| -> usize { rects.iter().map(|rect| count_alpha(canvas, *rect)).sum() };
    let focus_pixels = hit.focus_ring.map_or(0, |ring| {
        let strips = [
            Rect::new(ring.x, ring.y, ring.width, 2),
            Rect::new(ring.x, ring.bottom() - 2, ring.width, 2),
            Rect::new(ring.x, ring.y, 2, ring.height),
            Rect::new(ring.right() - 2, ring.y, 2, ring.height),
        ];
        strips.iter().map(|rect| count_alpha(canvas, *rect)).sum()
    });
    let (sidebar_workspaces, sidebar_terminals) = sidebar_rows(hit);
    let report = SmokeReport {
        workspaces: hit.workspaces.len(),
        tabs: hit.tabs.len(),
        panes: hit.panes.len(),
        sidebar_pixels: count_alpha(canvas, regions.sidebar),
        tab_pixels: count_alpha(canvas, regions.tab_bar),
        terminal_tab_pixels: count_alpha(canvas, regions.terminal_tabs),
        divider_pixels: sum(&hit.dividers.iter().map(|d| d.rect).collect::<Vec<_>>()),
        surfaces: app
            .runtimes
            .values()
            .filter(|runtime| runtime.surface.is_some())
            .count(),
        sidebar_workspaces,
        sidebar_terminals,
        drop_pixels: super::rows::drop_pixels(app, canvas),
        text_pixels: hit
            .panes
            .iter()
            .map(|(rect, _)| count_alpha(canvas, app.pane_inner(*rect)))
            .sum(),
        palette_pixels: sum(&hit.palette_rows),
        files_pixels: sum(&hit.file_rows),
        settings_pixels: sum(&hit.settings_rows),
        focus_pixels,
        tooltip_pixels: hit.tooltip.map_or(0, |rect| count_alpha(canvas, rect)),
        welcome_pixels: sum(&hit.welcome_rows),
        layouts_pixels: sum(&hit.layouts_rows),
    };
    (report, border_pixels)
}
