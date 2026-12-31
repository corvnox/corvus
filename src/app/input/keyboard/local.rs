// SPDX-License-Identifier: GPL-3.0-or-later

//! Local modifier-free shortcuts (rename and zoom).

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn key(app: &mut CorvusApp, logical: &Key) -> bool {
    match logical {
        Key::Named(NamedKey::F2) => {
            if app.sidebar.keyboard_focused
                && let Some(item) = app.sidebar.focus.clone()
            {
                app.start_inline_rename(&item);
            } else if let Some(tab) = app.workspace.active() {
                let id = tab.id;
                app.start_inline_rename_tab(id);
            }
            true
        }
        Key::Named(NamedKey::F6) => {
            app.toggle_zoom();
            true
        }
        _ => false,
    }
}
