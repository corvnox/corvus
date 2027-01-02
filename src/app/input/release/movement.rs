// SPDX-License-Identifier: GPL-3.0-or-later

//! Pointer motion: divider drag ratios and terminal motion forwarding.

use crate::model::split::ratio_for_pointer;

use super::super::super::state::{CorvusApp, DragState};
use super::super::press::pane_inner_rect;

/// Handles pointer motion, updating divider drag ratios or terminal mouse motion.
pub fn on_mouse_move(app: &mut CorvusApp, x: f64, y: f64) {
    app.pointer = (x, y);
    if app.text.scrollbar.is_some() {
        app.scrollbar_drag(x, y);
        return;
    }
    if let Some(pane) = app.text.selecting {
        app.update_selection(pane, x, y);
        return;
    }
    if let Some(drag) = app.drag {
        match drag {
            DragState::Divider { split, area, axis } => {
                let scale = app.scale as f32;
                let min_px = (scale * app.config.layout.min_pane_px as f32).round() as u32;
                let ratio = ratio_for_pointer(area, axis, app.split_gap_px(), (x, y), min_px);
                if let Some(tab_id) = app.workspace.active_tab_id()
                    && let Some(tab) = app.workspace.tab_mut(tab_id)
                {
                    let _ = tab.tree.set_ratio(split, ratio);
                }
            }
            DragState::Sidebar {
                start_x,
                start_width,
            } => {
                let delta = (x - start_x) / app.scale;
                let width = (start_width as f64 + delta).round().max(0.0) as u32;
                app.sidebar.set_sidebar_width(width);
            }
        }
        app.dirty = true;
        return;
    }
    if app.chrome_drag.is_some() {
        crate::app::drag::update_drag(app, x, y);
        return;
    }
    let xi = x as i32;
    let yi = y as i32;
    if app.context.is_some() {
        let hover = app.hit.context_at(xi, yi);
        if let Some(menu) = app.context.as_mut()
            && menu.hover != hover
        {
            menu.hover = hover;
            app.dirty = true;
        }
        return;
    }
    let overlay = app.modal.is_some() || app.palette.is_some();
    super::hover::update(app, xi, yi, overlay);
    if app.palette.is_some() {
        if let Some(index) = app.hit.palette_at(xi, yi)
            && let Some(state) = app.palette.as_mut()
            && state.selected != index
        {
            state.selected = index;
            app.dirty = true;
        }
        return;
    }
    if overlay {
        return;
    }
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
