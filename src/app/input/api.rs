// SPDX-License-Identifier: GPL-3.0-or-later

//! App-facing input method wrappers delegating to input routers.

use winit::event::{ElementState, MouseButton};
use winit::keyboard::{Key, ModifiersState, PhysicalKey};

use super::super::state::CorvusApp;
use super::{keyboard, press, release, wheel};

impl CorvusApp {
    /// Handles a key event routed from the host.
    #[allow(clippy::too_many_arguments)]
    pub fn on_key(
        &mut self,
        physical: PhysicalKey,
        logical: &Key,
        text: Option<&str>,
        state: ElementState,
        mods: ModifiersState,
        repeat: bool,
    ) {
        keyboard::on_key(self, physical, logical, text, state, mods, repeat);
    }

    /// Handles committed IME text.
    pub fn on_ime(&mut self, text: &str) {
        keyboard::on_ime(self, text);
    }

    /// Handles a mouse button press.
    pub fn on_mouse_press(&mut self, x: f64, y: f64, button: MouseButton, mods: ModifiersState) {
        press::on_mouse_press(self, x, y, button, mods);
    }

    /// Handles pointer motion.
    pub fn on_mouse_move(&mut self, x: f64, y: f64) {
        release::on_mouse_move(self, x, y);
    }

    /// Handles a mouse button release.
    pub fn on_mouse_release(&mut self, x: f64, y: f64, button: MouseButton, mods: ModifiersState) {
        release::on_mouse_release(self, x, y, button, mods);
    }

    /// Handles wheel scrolling.
    pub fn on_wheel(&mut self, lines: i32) {
        wheel::on_wheel(self, lines);
    }
}
