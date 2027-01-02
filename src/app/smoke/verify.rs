// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke-mode paint verification: fails when chrome or panes are not painted.

use window::ui::Canvas;

use crate::error::CorvusError;
use crate::ui::hit::HitMap;

use super::report::SmokeReport;
use crate::app::state::CorvusApp;

/// Verifies that workspace bar, tabs, overlays, sidebar and panes were painted.
pub fn verify_painted(
    app: &CorvusApp,
    canvas: &Canvas,
    hit: &HitMap,
) -> Result<SmokeReport, CorvusError> {
    let (report, border_pixels) = super::verify_metrics::collect(app, canvas, hit);
    if super::verify_ok::ok(app, hit, &report, border_pixels) {
        return Ok(report);
    }
    Err(CorvusError::Render(format!(
        "smoke verification failed: workspaces={} tabs={} panes={} surfaces={} \
         sidebar_px={} tab_px={} term_tab_px={} divider_px={} border_px={} \
         sidebar_items={} sidebar_ws={} sidebar_terms={} drop_px={} text_px={} \
         palette_px={} files_px={} settings_px={} focus_px={} tooltip_px={} \
         welcome_px={} layouts_px={}",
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
        report.drop_pixels,
        report.text_pixels,
        report.palette_pixels,
        report.files_pixels,
        report.settings_pixels,
        report.focus_pixels,
        report.tooltip_pixels,
        report.welcome_pixels,
        report.layouts_pixels
    )))
}
