// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard routing for the layout manager overlay.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Routes one key to the layout manager; consumes all keys while open.
    pub fn layouts_key(&mut self, logical: &Key, text: Option<&str>, escape: bool) -> bool {
        let Some(state) = self.layouts_panel.as_ref() else {
            return false;
        };
        if state.edit.is_some() {
            if escape {
                self.layouts_edit_cancel();
                return true;
            }
            match logical {
                Key::Named(NamedKey::Enter) => self.layouts_edit_commit(),
                Key::Named(NamedKey::Backspace) => self.layouts_edit_backspace(),
                Key::Named(NamedKey::Space) => self.layouts_edit_push(' '),
                Key::Character(chars) => {
                    for ch in text.unwrap_or(chars.as_str()).chars() {
                        self.layouts_edit_push(ch);
                    }
                }
                _ => {}
            }
            return true;
        }
        if escape {
            self.layouts_panel = None;
            self.dirty = true;
            return true;
        }
        match logical {
            Key::Named(NamedKey::ArrowDown) => self.layouts_move(1),
            Key::Named(NamedKey::ArrowUp) => self.layouts_move(-1),
            Key::Named(NamedKey::PageDown) => self.layouts_move(8),
            Key::Named(NamedKey::PageUp) => self.layouts_move(-8),
            Key::Named(NamedKey::Enter) => self.layouts_activate_selected(),
            Key::Named(NamedKey::Delete) => self.layouts_delete_selected(),
            Key::Character(chars) => match chars.as_str().to_ascii_lowercase().as_str() {
                "s" => self.layouts_start_save(),
                "r" => self.layouts_start_rename(),
                "d" => self.layouts_duplicate_selected(),
                "m" => self.layouts_toggle_default(),
                _ => {}
            },
            _ => {}
        }
        true
    }
}
