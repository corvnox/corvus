// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal mouse forwarding and pane geometry lookups.

use winit::event::{ElementState, MouseButton};
use winit::keyboard::ModifiersState;

use crate::geometry::Rect;
use crate::model::ids::PaneId;

use super::super::super::state::CorvusApp;

pub(super) fn pane_at(app: &CorvusApp, x: i32, y: i32) -> Option<PaneId> {
    app.hit
        .panes
        .iter()
        .find(|(rect, _)| rect.contains(x, y))
        .map(|(_, pane)| *pane)
}

pub(super) fn send_terminal_mouse(
    app: &mut CorvusApp,
    pane: PaneId,
    state: ElementState,
    button: MouseButton,
    mods: ModifiersState,
) -> bool {
    let Some(inner) = pane_inner_rect(app, pane) else {
        return false;
    };
    let cell = app.metrics.cell;
    let (px, py) = app.pointer;
    let Some(runtime) = app.runtimes.get_mut(&pane) else {
        return false;
    };
    let grid = window::input::MouseGrid::new(cell, runtime.cols as usize, runtime.rows as usize);
    let local = winit::dpi::PhysicalPosition::new(px - inner.x as f64, py - inner.y as f64);
    if let Some(event) = window::input::map_mouse_input(state, button, mods, local, grid)
        && runtime.send_mouse(&event).unwrap_or(false)
    {
        app.dirty = true;
        return true;
    }
    false
}

/// Finds the inner rectangle of a pane in the active layout.
pub(crate) fn pane_inner_rect(app: &CorvusApp, pane: PaneId) -> Option<Rect> {
    let regions = app.regions(app.size.0, app.size.1);
    let layout = app.active_split_layout(regions.panes);
    layout
        .slots
        .iter()
        .find(|slot| slot.pane == pane)
        .map(|slot| app.pane_inner(slot.rect))
}
