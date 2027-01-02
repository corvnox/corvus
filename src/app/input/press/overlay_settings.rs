// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings panel click handling.

use crate::app::state::CorvusApp;

pub(super) fn press(app: &mut CorvusApp, xi: i32, yi: i32) -> bool {
    if app.settings.is_none() {
        return false;
    }
    let hit = |rect: Option<crate::geometry::Rect>| rect.is_some_and(|r| r.contains(xi, yi));
    if hit(app.hit.settings_close) {
        app.settings_close();
        return true;
    }
    if hit(app.hit.settings_save) {
        app.settings_save();
        return true;
    }
    if hit(app.hit.settings_revert) {
        app.settings_revert();
        return true;
    }
    if hit(app.hit.settings_reset) {
        app.settings_reset();
        return true;
    }
    if hit(app.hit.settings_tab_general) {
        if app
            .settings
            .as_ref()
            .is_some_and(|state| state.tab != crate::app::SettingsTab::General)
        {
            app.settings_toggle_tab();
        }
        return true;
    }
    if hit(app.hit.settings_tab_keys) {
        if app
            .settings
            .as_ref()
            .is_some_and(|state| state.tab != crate::app::SettingsTab::Keys)
        {
            app.settings_toggle_tab();
        }
        return true;
    }
    if hit(app.hit.settings_search) {
        app.settings_toggle_search();
        return true;
    }
    if let Some(index) = app.hit.settings_row_at(xi, yi) {
        let delta = index as i32 - app.settings.as_ref().map_or(0, |s| s.selected) as i32;
        app.settings_move(delta);
        app.settings_activate_selected();
        return true;
    }
    if app
        .hit
        .settings_panel
        .is_some_and(|rect| !rect.contains(xi, yi))
    {
        app.settings_close();
    }
    true
}
