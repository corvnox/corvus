// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard, IME and shortcut routing for the Corvus app.

mod ime;
mod key;
mod modal;
mod palette;
mod search;
mod shortcuts;

pub use ime::on_ime;
pub use key::on_key;
