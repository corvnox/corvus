// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyboard, IME and shortcut routing for the Corvus app.

mod context;
mod ime;
mod inline;
mod key;
mod key_escape;
mod local;
mod modal;
mod palette;
mod search;
mod shortcuts;
mod sidebar;

pub use ime::on_ime;
pub use key::on_key;
