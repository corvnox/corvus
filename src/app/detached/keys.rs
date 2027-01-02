// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard routing for the detached sessions panel.

use winit::keyboard::{Key, NamedKey};

use crate::app::state::CorvusApp;

impl CorvusApp {
    /// Routes one key to the detached sessions panel; consumes keys while open.
    pub fn detached_key(&mut self, logical: &Key, escape: bool) -> bool {
        if self.detached.is_none() {
            return false;
        }
        if escape {
            self.detached = None;
            self.dirty = true;
            return true;
        }
        match logical {
            Key::Named(NamedKey::ArrowDown) => self.detached_move(1),
            Key::Named(NamedKey::ArrowUp) => self.detached_move(-1),
            Key::Named(NamedKey::Enter) => self.detached_reattach_selected(),
            Key::Character(chars) if chars.as_str().eq_ignore_ascii_case("r") => {
                self.detached_refresh();
            }
            _ => {}
        }
        true
    }
}
