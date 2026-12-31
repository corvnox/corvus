// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level tab model.

mod color;
mod item;
mod ops;

pub use color::{MAX_ACCENT_BYTES, sanitize_accent, tab_kind_hint};
pub use item::{MAX_TITLE_CHARS, Tab};
