// SPDX-License-Identifier: GPL-3.0-or-later

//! Shortcut chord parsing, validation and key-event matching.

mod keys;
mod parse;
mod validate;

pub(crate) use validate::{chord_from_key, matches, validate_shortcuts, validate_shortcuts_error};
