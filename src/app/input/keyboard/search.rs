// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar search field keyboard editing.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn key(app: &mut CorvusApp, logical: &Key, text: Option<&str>, escape: bool) {
    if escape {
        app.search_focused = false;
        app.sidebar.set_query("");
        app.dirty = true;
        return;
    }
    match logical {
        Key::Named(NamedKey::Enter) => app.search_focused = false,
        Key::Named(NamedKey::Backspace) => app.sidebar.pop_query_char(),
        Key::Named(NamedKey::Space) => app.sidebar.push_query_char(' '),
        Key::Character(chars) => {
            for ch in text.unwrap_or(chars.as_str()).chars() {
                app.sidebar.push_query_char(ch);
            }
        }
        _ => {}
    }
    app.dirty = true;
}
