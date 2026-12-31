// SPDX-License-Identifier: GPL-3.0-or-later

//! IME commit routing to modals, search or the active terminal.

use crate::app::state::CorvusApp;

use super::super::super::actions::modal_text;
use super::shortcuts::active_pane;

/// Routes committed IME text to a modal or the active terminal.
pub fn on_ime(app: &mut CorvusApp, text: &str) {
    if app.modal.is_some() {
        modal_text(app, text);
        app.dirty = true;
        return;
    }
    if app.search_focused {
        for ch in text.chars() {
            app.sidebar.push_query_char(ch);
        }
        app.dirty = true;
        return;
    }
    if let Some(pane) = active_pane(app)
        && let Some(runtime) = app.runtimes.get_mut(&pane)
    {
        let _ = runtime.send_ime(text);
        app.dirty = true;
    }
}
