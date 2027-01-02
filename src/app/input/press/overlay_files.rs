// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel click handling.

use crate::app::state::CorvusApp;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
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
    false
}
