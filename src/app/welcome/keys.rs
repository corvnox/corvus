// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard handling for the welcome overlay.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Routes one key to the welcome overlay; consumes all keys while open.
    pub fn welcome_key(&mut self, logical: &Key, escape: bool) -> bool {
        if self.welcome.is_none() {
            return false;
        }
        if escape {
            self.close_welcome();
            return true;
        }
        match logical {
            Key::Named(NamedKey::ArrowDown) => self.welcome_move(1),
            Key::Named(NamedKey::ArrowUp) => self.welcome_move(-1),
            Key::Named(NamedKey::PageDown) => self.welcome_move(6),
            Key::Named(NamedKey::PageUp) => self.welcome_move(-6),
            Key::Named(NamedKey::Enter) => self.welcome_activate_selected(),
            _ => {}
        }
        true
    }
}
