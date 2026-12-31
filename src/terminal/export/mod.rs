// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded scrollback export for the active pane.

mod file;
mod text;

pub use file::save_export;
pub use text::{MAX_EXPORT_BYTES, export_text};
