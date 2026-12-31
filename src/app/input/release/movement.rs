// SPDX-License-Identifier: GPL-3.0-or-later

//! Pointer motion: divider drag ratios and terminal motion forwarding.

use crate::model::split::ratio_for_pointer;

use super::super::super::state::CorvusApp;
use super::super::press::pane_inner_rect;

/// Handles pointer motion, updating divider drag ratios or terminal mouse motion.
pub fn on_mouse_move(app: &mut CorvusApp, x: f64, y: f64) {
    app.pointer = (x, y);
    if let Some(drag) = app.drag {
        let scale = app.scale as f32;
        let min_px = (scale * app.config.layout.min_pane_px as f32).round() as u32;
        let ratio = ratio_for_pointer(drag.area, drag.axis, app.divider_px(), (x, y), min_px);
        if let Some(tab_id) = app.workspace.active_tab
            && let Some(tab) = app.workspace.tab_mut(tab_id)
        {
            let _ = tab.tree.set_ratio(drag.split, ratio);
        }
        app.dirty = true;
        return;
    }
    if app.modal.is_some() || app.palette.is_some() || app.context.is_some() {
        return;
    }
    let xi = x as i32;
    let yi = y as i32;
    let pane = app
        .hit
        .panes
        .iter()
        .find(|(rect, _)| rect.contains(xi, yi))
        .map(|(_, pane)| *pane);
    let Some(pane) = pane else {
        return;
    };
    let Some(inner) = pane_inner_rect(app, pane) else {
        return;
    };
    let cell = app.metrics.cell;
    let mods = app.modifiers;
    let Some(runtime) = app.runtimes.get_mut(&pane) else {
        return;
    };
    let grid = window::input::MouseGrid::new(cell, runtime.cols as usize, runtime.rows as usize);
    let local = winit::dpi::PhysicalPosition::new(x - inner.x as f64, y - inner.y as f64);
    let event = window::input::map_cursor_moved(local, mods, grid);
    if runtime.send_mouse(&event).unwrap_or(false) {
        app.dirty = true;
    }
}
