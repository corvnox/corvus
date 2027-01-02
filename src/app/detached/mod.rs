// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached daemon session listing and explicit interactive reattach.

mod keys;
mod list;
mod model;
mod ops;
mod reattach;

pub use model::DetachedState;
