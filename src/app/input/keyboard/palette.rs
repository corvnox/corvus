// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette keyboard navigation.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

pub(super) fn key(app: &mut CorvusApp, logical: &Key, text: Option<&str>, escape: bool) {
    if escape {
        app.palette = None;
        app.dirty = true;
        return;
    }
    match logical {
        Key::Named(NamedKey::Enter) => {
            let action = app
                .palette
                .as_ref()
                .and_then(|state| state.selected_action(app.language));
            app.palette = None;
            if let Some(action) = action {
                app.run_command(action);
            }
        }
        Key::Named(NamedKey::ArrowDown) => {
            if let Some(state) = app.palette.as_mut() {
                state.move_selection(1, app.language);
            }
            app.dirty = true;
        }
        Key::Named(NamedKey::ArrowUp) => {
            if let Some(state) = app.palette.as_mut() {
                state.move_selection(-1, app.language);
            }
            app.dirty = true;
        }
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
