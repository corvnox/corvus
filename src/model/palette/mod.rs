// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette action catalog and filtering.

mod action;
mod catalog;
mod table;

pub use action::CommandAction;
pub use catalog::{Command, catalog, filter_commands};
