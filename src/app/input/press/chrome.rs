// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome press routing: sidebar, workspace/tab bar, tree rows and dividers.

mod bar;
mod sidebar;
mod tree;

use super::super::super::state::{CorvusApp, DragState};

/// Returns `true` when a chrome control consumed the press.
pub(super) fn handle_chrome_press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if sidebar::press(app, xi, yi) {
        return true;
    }
    if bar::press(app, xi, yi) {
        return true;
    }
    if tree::press(app, xi, yi) {
        return true;
    }
    for divider in &app.hit.dividers {
        if divider.rect.contains(xi, yi) {
            app.drag = Some(DragState::Divider {
                split: divider.split,
                area: divider.area,
                axis: divider.axis,
            });
            app.dirty = true;
            return true;
        }
    }
    false
}
