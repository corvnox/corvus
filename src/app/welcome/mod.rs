// SPDX-License-Identifier: GPL-3.0-or-later

//! Welcome / first-run overlay state and actions.

mod entries;
mod entries_recent;
mod keys;
mod model;
mod ops;

pub use entries::{cheatsheet, entries as welcome_entries};
pub use model::WelcomeState;
