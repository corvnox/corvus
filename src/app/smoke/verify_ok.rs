// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke acceptance predicate over painted regions and hit counts.

use crate::app::state::CorvusApp;
use crate::ui::hit::HitMap;

use super::report::SmokeReport;

pub(super) fn ok(
    app: &CorvusApp,
    hit: &HitMap,
    report: &SmokeReport,
    border_pixels: usize,
) -> bool {
    report.workspaces >= 2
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
        && report.text_pixels > 0
        && report.palette_pixels > 0
        && !hit.palette_rows.is_empty()
        && report.files_pixels > 0
        && hit.file_panel.is_some()
        && !hit.file_rows.is_empty()
        && report.settings_pixels > 0
        && hit.settings_panel.is_some()
        && !hit.settings_rows.is_empty()
        && report.focus_pixels > 0
        && hit.focus_ring.is_some()
        && report.tooltip_pixels > 0
        && hit.tooltip.is_some()
        && report.welcome_pixels > 0
        && !hit.welcome_rows.is_empty()
        && report.layouts_pixels > 0
        && !hit.layouts_rows.is_empty()
        && report.sidebar_pixels > 0
        && report.tab_pixels > 0
        && report.terminal_tab_pixels > 0
        && report.divider_pixels > 0
        && border_pixels > 0
        && !hit.dividers.is_empty()
}
