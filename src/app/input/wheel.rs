// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse wheel scrollback routing for panes under the pointer.

use super::super::state::CorvusApp;

/// Scrolls the pane under the pointer by `lines` (positive = up/history).
pub fn on_wheel(app: &mut CorvusApp, lines: i32) {
    if app.modal.is_some() || app.palette.is_some() || app.context.is_some() {
        return;
    }
    let x = app.pointer.0 as i32;
    let y = app.pointer.1 as i32;
    let pane = app
        .hit
        .panes
        .iter()
        .find(|(rect, _)| rect.contains(x, y))
        .map(|(_, pane)| *pane);
    let Some(pane) = pane else {
        return;
    };
    if let Some(runtime) = app.runtimes.get_mut(&pane)
        && runtime.is_live()
    {
        runtime.scroll_lines(lines);
        app.dirty = true;
    }
}
