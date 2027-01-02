// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse wheel routing: overlays, sidebar/bar scrolling and pane scrollback.

use crate::app::modal::ModalState;

use super::super::state::CorvusApp;

/// Routes wheel input in `lines` (positive = up/history).
pub fn on_wheel(app: &mut CorvusApp, lines: i32) {
    if app.modal.is_some() {
        if let Some(ModalState::Theme(state)) = app.modal.as_mut() {
            state.scroll = (state.scroll - lines * 24).clamp(0, 600);
            app.dirty = true;
        }
        return;
    }
    if app.welcome.is_some() {
        app.welcome_move(-lines);
        return;
    }
    if app.layouts_panel.is_some() {
        app.layouts_move(-lines);
        return;
    }
    if app.detached.is_some() {
        app.detached_move(-lines);
        return;
    }
    if app.settings.is_some() {
        app.settings_scroll(-lines);
        return;
    }
    if app.files.is_some() {
        app.files_scroll(-lines);
        return;
    }
    if app.palette.is_some() {
        app.palette_move(-lines);
        return;
    }
    if app.context.is_some() {
        return;
    }
    let x = app.pointer.0 as i32;
    let y = app.pointer.1 as i32;
    let regions = app.regions(app.size.0, app.size.1);
    if app.sidebar.visible && regions.sidebar.contains(x, y) {
        let step = (34.0 * app.scale) as i32 * lines;
        let max = app.hit.sidebar_scroll_max;
        app.sidebar.scroll_by(-step, max);
        app.dirty = true;
        return;
    }
    if regions.tab_bar.contains(x, y) {
        let step = (44.0 * app.scale) as i32 * lines;
        let max = app.hit.workspace_scroll_max;
        app.scroll.workspace = (app.scroll.workspace - step).clamp(0, max);
        app.dirty = true;
        return;
    }
    if regions.terminal_tabs.contains(x, y) {
        let step = (44.0 * app.scale) as i32 * lines;
        let max = app.hit.tab_scroll_max;
        app.scroll.tab = (app.scroll.tab - step).clamp(0, max);
        app.dirty = true;
        return;
    }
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
