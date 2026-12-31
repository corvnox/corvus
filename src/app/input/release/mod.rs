// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse movement, divider dragging and release handling.

mod buttons;
mod movement;

pub use buttons::on_mouse_release;
pub use movement::on_mouse_move;
