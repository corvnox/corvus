// SPDX-License-Identifier: GPL-3.0-or-later

//! Verifying sidebar, tabs, pane borders and dividers were really painted.

use window::ui::Canvas;

use crate::error::CorvusError;
use crate::ui::hit::HitMap;

use super::report::{SmokeReport, count_alpha};
use crate::app::state::CorvusApp;

/// Verifies that sidebar, tabs, pane borders and dividers were really painted.
pub fn verify_painted(
    app: &CorvusApp,
    canvas: &Canvas,
    hit: &HitMap,
) -> Result<SmokeReport, CorvusError> {
    let regions = app.regions(canvas.width(), canvas.height());
    let sidebar_pixels = count_alpha(canvas, regions.sidebar);
    let tab_pixels = count_alpha(canvas, regions.tab_bar);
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
    let report = SmokeReport {
        tabs: hit.tabs.len(),
        panes: hit.panes.len(),
        sidebar_pixels,
        tab_pixels,
        divider_pixels,
        surfaces,
    };
    let ok = report.tabs >= 2
        && report.panes >= 2
        && report.surfaces >= 1
        && app.sidebar.visible
        && hit.new_tab.is_some()
        && hit.manage_ssh.is_some()
        && !hit.sidebar_items.is_empty()
        && report.sidebar_pixels > 0
        && report.tab_pixels > 0
        && report.divider_pixels > 0
        && border_pixels > 0
        && !hit.dividers.is_empty();
    if !ok {
        return Err(CorvusError::Render(format!(
            "smoke verification failed: tabs={} panes={} surfaces={} sidebar_px={} tab_px={} divider_px={} border_px={} sidebar_items={}",
            report.tabs,
            report.panes,
            report.surfaces,
            report.sidebar_pixels,
            report.tab_pixels,
            report.divider_pixels,
            border_pixels,
            hit.sidebar_items.len()
        )));
    }
    Ok(report)
}

impl CorvusApp {
    /// Whether cursor animation should schedule ~30fps redraws.
    #[must_use]
    pub fn cursor_anim_active(&self) -> bool {
        crate::terminal::cursor_animates(&self.config)
            && self
                .workspace
                .active()
                .is_some_and(|tab| self.runtimes.contains_key(&tab.active_pane))
    }
}
