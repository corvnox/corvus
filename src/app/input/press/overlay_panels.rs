// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager and welcome panel click handling.

use crate::app::state::CorvusApp;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if app.layouts_panel.is_some() {
        if app.hit.layouts_close.is_some_and(|r| r.contains(xi, yi))
            || app.hit.layouts_panel.is_some_and(|r| !r.contains(xi, yi))
        {
            app.layouts_panel = None;
            app.dirty = true;
            return true;
        }
        if let Some(index) = app.hit.layouts_row_at(xi, yi) {
            app.layouts_move(
                index as i32 - app.layouts_panel.as_ref().map_or(0, |s| s.selected) as i32,
            );
            app.layouts_activate_selected();
        }
        return true;
    }
    if app.welcome.is_some() {
        if app.hit.welcome_close.is_some_and(|r| r.contains(xi, yi))
            || app.hit.welcome_panel.is_some_and(|r| !r.contains(xi, yi))
        {
            app.close_welcome();
            return true;
        }
        if let Some(index) = app.hit.welcome_row_at(xi, yi) {
            app.welcome_click(index);
        }
        return true;
    }
    if app.files.is_some() {
        if app.hit.file_close.is_some_and(|rect| rect.contains(xi, yi)) {
            app.files = None;
            app.dirty = true;
            return true;
        }
        if app
            .hit
            .file_open_system
            .is_some_and(|rect| rect.contains(xi, yi))
        {
            app.files_open_selected_system();
            return true;
        }
        if app
            .hit
            .file_insert
            .is_some_and(|rect| rect.contains(xi, yi))
        {
            app.files_insert_selected();
            return true;
        }
        if let Some(index) = app.hit.file_row_at(xi, yi) {
            app.files_click_row(index);
            return true;
        }
        if app
            .hit
            .file_panel
            .is_some_and(|rect| !rect.contains(xi, yi))
        {
            app.files = None;
            app.dirty = true;
        }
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
