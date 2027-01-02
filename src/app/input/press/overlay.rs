// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal, panels, palette and context menu press routing.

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
    if app.detached.is_some() && super::overlay_detached::press(app, xi, yi) {
        return true;
    }
    if (app.layouts_panel.is_some() || app.welcome.is_some())
        && super::overlay_panels::press(app, xi, yi)
    {
        return true;
    }
    if app.settings.is_some() && super::overlay_settings::press(app, xi, yi) {
        return true;
    }
    if app.files.is_some() && super::overlay_files::press(app, xi, yi) {
        return true;
    }
    if app.palette.is_some() {
        if let Some(index) = app.hit.palette_at(xi, yi) {
            app.palette_click(index);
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
                .and_then(|menu| menu.items.get(index))
                .filter(|item| item.enabled)
                .map(|item| item.action.clone());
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
