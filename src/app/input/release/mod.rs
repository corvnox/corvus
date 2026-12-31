// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse movement, divider dragging and release handling.

mod buttons;
mod click;
mod hover;
mod movement;

pub use buttons::on_mouse_release;
pub use movement::on_mouse_move;
