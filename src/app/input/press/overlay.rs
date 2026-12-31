// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal, palette and context menu press handling.

use crate::app::actions::handle_modal_hit;
use crate::app::state::CorvusApp;

/// Returns `true` when an overlay consumed the press.
pub(super) fn handle_overlay_press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if app.modal.is_some() {
        if let Some(hit) = app.hit.modal_at(xi, yi).cloned() {
            handle_modal_hit(app, hit);
        }
        return true;
    }
    if app.palette.is_some() {
        if let Some(index) = app.hit.palette_at(xi, yi) {
            if let Some(state) = app.palette.as_mut() {
                state.selected = index;
            }
            let action = app
                .palette
                .as_ref()
                .and_then(|state| state.selected_action(app.language));
            app.palette = None;
            if let Some(action) = action {
                app.run_command(action);
            }
        } else {
            app.palette = None;
            app.dirty = true;
        }
        return true;
    }
    if app.context.is_some() {
        if let Some(index) = app.hit.context_at(xi, yi) {
            let action = app
                .context
                .as_ref()
                .and_then(|menu| menu.items.get(index).map(|item| item.action.clone()));
            app.context = None;
            if let Some(action) = action {
                app.dispatch_context(action);
            }
        } else {
            app.context = None;
            app.dirty = true;
        }
        return true;
    }
    false
}
