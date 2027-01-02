// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal text layer: selection, copy mode, scrollback search and scrollbar.

mod access;
mod clipboard;
mod context;
mod copy;
mod copy_key;
mod geometry;
mod model;
mod scrollbar;
mod search;
mod search_key;
mod selection;

pub use model::{PaneText, TextState};
