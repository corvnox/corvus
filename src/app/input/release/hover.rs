// SPDX-License-Identifier: GPL-3.0-or-later

//! Computing pointer hover state for chrome controls and sidebar rows.

use std::time::Instant;

use crate::ui::model::{ChromeButton, ChromeHover};

use super::super::super::state::CorvusApp;

pub(super) fn update(app: &mut CorvusApp, xi: i32, yi: i32, overlay: bool) {
    let mut hover = ChromeHover::default();
    let mut sidebar_hover = None;
    let mut sidebar_resize = false;
    if !overlay {
        for (rect, item) in &app.hit.sidebar_items {
            if rect.contains(xi, yi) {
                sidebar_hover = Some(item.clone());
                break;
            }
        }
        sidebar_resize = app
            .hit
            .sidebar_resize
            .is_some_and(|rect| rect.contains(xi, yi));
        hover.workspace = app
            .hit
            .workspaces
            .iter()
            .find(|hit| hit.rect.contains(xi, yi))
            .map(|hit| hit.workspace);
        hover.tab = app
            .hit
            .tabs
            .iter()
            .find(|hit| hit.rect.contains(xi, yi))
            .map(|hit| hit.tab);
        hover.divider = app
            .hit
            .dividers
            .iter()
            .find(|hit| hit.rect.contains(xi, yi))
            .map(|hit| hit.split);
        hover.button = button_at(app, xi, yi);
        hover.workspace_close = app
            .hit
            .workspaces
            .iter()
            .find(|hit| hit.close.is_some_and(|close| close.contains(xi, yi)))
            .map(|hit| hit.workspace);
        hover.tab_close = app
            .hit
            .tabs
            .iter()
            .find(|hit| hit.close.is_some_and(|close| close.contains(xi, yi)))
            .map(|hit| hit.tab);
    }
    hover.sidebar_resize = sidebar_resize;
    if app.hover != hover || app.hover_sidebar != sidebar_hover {
        app.hover = hover;
        app.hover_sidebar = sidebar_hover;
        app.anim.hover_started = Instant::now();
        app.dirty = true;
    }
}

fn button_at(app: &CorvusApp, x: i32, y: i32) -> Option<ChromeButton> {
    let pairs = [
        (app.hit.sidebar_toggle, ChromeButton::SidebarToggle),
        (app.hit.new_workspace, ChromeButton::NewWorkspace),
        (app.hit.new_tab, ChromeButton::NewTab),
        (app.hit.manage_ssh, ChromeButton::ManageSsh),
        (
            app.hit.sidebar_new_workspace,
            ChromeButton::SidebarNewWorkspace,
        ),
        (
            app.hit.sidebar_new_terminal,
            ChromeButton::SidebarNewTerminal,
        ),
        (app.hit.sidebar_toggle_all, ChromeButton::SidebarToggleAll),
        (app.hit.quick_open_button, ChromeButton::QuickOpen),
        (app.hit.files_button, ChromeButton::Files),
        (app.hit.settings_button, ChromeButton::Settings),
        (app.hit.welcome_button, ChromeButton::Welcome),
    ];
    pairs
        .into_iter()
        .find(|(rect, _)| rect.is_some_and(|rect| rect.contains(x, y)))
        .map(|(_, button)| button)
}
