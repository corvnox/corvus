// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline rename keyboard editing.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn key(app: &mut CorvusApp, logical: &Key, text: Option<&str>, escape: bool) -> bool {
    if escape {
        app.cancel_inline_rename();
        return true;
    }
    match logical {
        Key::Named(NamedKey::Enter) => app.commit_inline_rename(),
        Key::Named(NamedKey::Backspace) => {
            if let Some(state) = app.inline_rename.as_mut() {
                state.value.pop();
            }
            app.dirty = true;
        }
        Key::Named(NamedKey::Space) => push_text(app, " "),
        Key::Character(chars) => push_text(app, text.unwrap_or(chars.as_str())),
        _ => return true,
    }
    true
}

fn push_text(app: &mut CorvusApp, input: &str) {
    let Some(state) = app.inline_rename.as_mut() else {
        return;
    };
    for ch in input.chars() {
        if !ch.is_control() && state.value.chars().count() < 64 {
            state.value.push(ch);
        }
    }
    app.dirty = true;
}
