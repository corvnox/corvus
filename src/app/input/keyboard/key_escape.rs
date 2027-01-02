// SPDX-License-Identifier: GPL-3.0-or-later

//! Escape cancels an active chrome drag when no overlay is open.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn cancel_chrome_drag(app: &mut CorvusApp, logical: &Key) -> bool {
    if !matches!(logical, Key::Named(NamedKey::Escape))
        || app.chrome_drag.is_none()
        || app.modal.is_some()
        || app.palette.is_some()
        || app.settings.is_some()
        || app.files.is_some()
        || app.context.is_some()
        || app.welcome.is_some()
        || app.layouts_panel.is_some()
        || app.detached.is_some()
    {
        return false;
    }
    app.chrome_drag = None;
    app.pending_click = None;
    app.dirty = true;
    true
}
