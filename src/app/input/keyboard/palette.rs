// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette and quick-open keyboard navigation.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn key(app: &mut CorvusApp, logical: &Key, text: Option<&str>, escape: bool) {
    if escape {
        app.palette = None;
        app.dirty = true;
        return;
    }
    match logical {
        Key::Named(NamedKey::Enter) => app.palette_execute_selected(),
        Key::Named(NamedKey::ArrowDown) => app.palette_move(1),
        Key::Named(NamedKey::ArrowUp) => app.palette_move(-1),
        Key::Named(NamedKey::PageDown) => app.palette_move(8),
        Key::Named(NamedKey::PageUp) => app.palette_move(-8),
        Key::Named(NamedKey::Backspace) => {
            if let Some(state) = app.palette.as_mut() {
                state.backspace();
            }
            app.dirty = true;
        }
        Key::Named(NamedKey::Space) => {
            if let Some(state) = app.palette.as_mut() {
                state.push_char(' ');
            }
            app.dirty = true;
        }
        Key::Character(chars) => {
            let input = text.unwrap_or(chars.as_str());
            if let Some(state) = app.palette.as_mut() {
                for ch in input.chars() {
                    state.push_char(ch);
                }
            }
            app.dirty = true;
        }
        _ => {}
    }
}
