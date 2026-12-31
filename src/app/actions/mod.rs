// SPDX-License-Identifier: GPL-3.0-or-later

//! Action dispatch modules for commands, context menus and modal input.

mod commands;
mod context;
mod modal;

pub use modal::{
    handle_modal_hit, modal_backspace, modal_enter, modal_tab, modal_text, modal_toggle,
};
