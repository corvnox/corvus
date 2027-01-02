// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette action catalog and filtering.

mod action;
mod catalog;
mod fuzzy;
mod table;

pub use action::{CommandAction, PaletteAction};
pub use catalog::{Command, catalog, catalog_for, filter_commands, filter_commands_for};
pub use fuzzy::{FuzzyMatch, fuzzy_match};
