// SPDX-License-Identifier: GPL-3.0-or-later

//! Corvnox tab widget contract: metadata snapshot and dispatcher actions.

mod action;
mod item;
mod query;

pub use action::TabWidgetAction;
pub use item::{TabWidgetItem, TabWidgetSnapshot};
pub use query::build_tab_widget;

#[cfg(test)]
mod tests;
