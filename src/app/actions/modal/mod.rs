// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal control hits, prompt submission and modal keyboard editing.

mod edit_keys;
mod enter;
mod hit;
mod keys;
mod ssh_connect;
mod ssh_ops;
mod ssh_save;
mod theme_edit;
mod theme_files;
mod theme_hit;
mod theme_ops;
mod theme_pick;

pub use edit_keys::{modal_backspace, modal_text};
pub use enter::modal_enter;
pub use hit::handle_modal_hit;
pub use keys::{modal_tab, modal_toggle};
