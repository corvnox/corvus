// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu model: items, popup state and per-target builders.

mod action;
mod builder;
mod item;
mod target;

pub use action::ContextAction;
pub use builder::build_items;
pub use item::{ContextMenuItem, ContextMenuState};
pub use target::ContextTarget;
