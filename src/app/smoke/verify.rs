// SPDX-License-Identifier: GPL-3.0-or-later

//! Verifying workspaces, tabs, sidebar, pane borders and dividers painted.

use window::ui::Canvas;

use crate::error::CorvusError;
use crate::ui::hit::HitMap;

use super::report::{SmokeReport, count_alpha};
use super::rows::sidebar_rows;
use crate::app::state::CorvusApp;

/// Verifies that workspace bar, tabs, sidebar and panes were really painted.
pub fn verify_painted(
    app: &CorvusApp,
    canvas: &Canvas,
    hit: &HitMap,
) -> Result<SmokeReport, CorvusError> {
    let regions = app.regions(canvas.width(), canvas.height());
    let sidebar_pixels = count_alpha(canvas, regions.sidebar);
    let tab_pixels = count_alpha(canvas, regions.tab_bar);
    let terminal_tab_pixels = count_alpha(canvas, regions.terminal_tabs);
    let divider_pixels: usize = hit
        .dividers
        .iter()
        .map(|divider| count_alpha(canvas, divider.rect))
        .sum();
    let border_pixels: usize = hit
        .panes
        .iter()
        .map(|(rect, _)| count_alpha(canvas, *rect))
        .sum();
    let surfaces = app
        .runtimes
        .values()
        .filter(|runtime| runtime.surface.is_some())
        .count();
    let (sidebar_workspaces, sidebar_terminals) = sidebar_rows(hit);
    let drop_pixels = super::rows::drop_pixels(app, canvas);
    let report = SmokeReport {
        workspaces: hit.workspaces.len(),
        tabs: hit.tabs.len(),
        panes: hit.panes.len(),
        sidebar_pixels,
        tab_pixels,
        terminal_tab_pixels,
        divider_pixels,
        surfaces,
        sidebar_workspaces,
        sidebar_terminals,
        drop_pixels,
    };
    let ok = report.workspaces >= 2
        && report.tabs >= 2
        && report.panes >= 2
        && report.surfaces >= 1
        && app.sidebar.visible
        && hit.new_workspace.is_some()
        && hit.new_tab.is_some()
        && hit.manage_ssh.is_some()
        && !hit.sidebar_items.is_empty()
        && report.sidebar_workspaces >= 2
        && report.sidebar_terminals >= 2
        && report.drop_pixels > 0
        && report.sidebar_pixels > 0
        && report.tab_pixels > 0
        && report.terminal_tab_pixels > 0
        && report.divider_pixels > 0
        && border_pixels > 0
        && !hit.dividers.is_empty();
    if !ok {
        return Err(CorvusError::Render(format!(
            "smoke verification failed: workspaces={} tabs={} panes={} surfaces={} sidebar_px={} tab_px={} term_tab_px={} divider_px={} border_px={} sidebar_items={} sidebar_ws={} sidebar_terms={} drop_px={}",
            report.workspaces,
            report.tabs,
            report.panes,
            report.surfaces,
            report.sidebar_pixels,
            report.tab_pixels,
            report.terminal_tab_pixels,
            report.divider_pixels,
            border_pixels,
            hit.sidebar_items.len(),
            report.sidebar_workspaces,
            report.sidebar_terminals,
            report.drop_pixels
        )));
    }
    Ok(report)
}
