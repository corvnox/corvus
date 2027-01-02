// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached sessions panel click handling.

use crate::app::state::CorvusApp;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if app.detached.is_some() {
        if app.hit.detached_close.is_some_and(|r| r.contains(xi, yi))
            || app.hit.detached_panel.is_some_and(|r| !r.contains(xi, yi))
        {
            app.detached = None;
            app.dirty = true;
            return true;
        }
        if let Some(index) = app.hit.detached_row_at(xi, yi) {
            if let Some(state) = app.detached.as_mut() {
                state.selected = index;
            }
            app.detached_reattach_selected();
        }
        return true;
    }
    false
}
