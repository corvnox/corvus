// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse button release: divider drag completion and terminal mouse release.

use winit::event::{ElementState, MouseButton};
use winit::keyboard::ModifiersState;

use super::super::super::state::CorvusApp;
use super::super::press::pane_inner_rect;

/// Handles a mouse button release, ending divider drags.
pub fn on_mouse_release(
    app: &mut CorvusApp,
    x: f64,
    y: f64,
    button: MouseButton,
    mods: ModifiersState,
) {
    app.modifiers = mods;
    app.pointer = (x, y);
    if button == MouseButton::Left {
        if app.drag.take().is_some() {
            app.dirty = true;
            app.persist();
            return;
        }
        if super::click::finish(app) {
            return;
        }
        if app.scrollbar_release() {
            return;
        }
        if app.finish_selection() {
            return;
        }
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
    let Some(runtime) = app.runtimes.get_mut(&pane) else {
        return;
    };
    let grid = window::input::MouseGrid::new(cell, runtime.cols as usize, runtime.rows as usize);
    let local = winit::dpi::PhysicalPosition::new(x - inner.x as f64, y - inner.y as f64);
    if let Some(event) =
        window::input::map_mouse_input(ElementState::Released, button, mods, local, grid)
        && runtime.send_mouse(&event).unwrap_or(false)
    {
        app.dirty = true;
    }
}
