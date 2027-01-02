// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard handling for the files panel.

use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Routes one key to the open files panel; consumes all keys while open.
    pub fn files_key(
        &mut self,
        logical: &Key,
        text: Option<&str>,
        mods: ModifiersState,
        escape: bool,
    ) -> bool {
        if self.files.is_none() {
            return false;
        }
        if escape {
            self.files = None;
            self.dirty = true;
            return true;
        }
        if mods.alt_key() {
            if let Key::Character(chars) = logical {
                match chars.as_str().to_ascii_lowercase().as_str() {
                    "o" => self.files_open_selected_system(),
                    "i" => self.files_insert_selected(),
                    _ => {}
                }
            }
            return true;
        }
        match logical {
            Key::Named(NamedKey::ArrowDown) => self.files_move(1),
            Key::Named(NamedKey::ArrowUp) => self.files_move(-1),
            Key::Named(NamedKey::PageDown) => self.files_move(10),
            Key::Named(NamedKey::PageUp) => self.files_move(-10),
            Key::Named(NamedKey::ArrowRight) => self.files_expand_selected(),
            Key::Named(NamedKey::ArrowLeft) => self.files_collapse_selected(),
            Key::Named(NamedKey::Enter) => self.files_activate_selected(),
            Key::Named(NamedKey::Backspace) => self.files_backspace_filter(),
            Key::Named(NamedKey::Space) => self.files_push_filter(" "),
            Key::Character(chars) if !mods.control_key() && !mods.super_key() => {
                let input = text.unwrap_or(chars.as_str());
                self.files_push_filter(input);
            }
            _ => {}
        }
        true
    }
}
