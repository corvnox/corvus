// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure geometry layout of the split tree into pane and divider rectangles.

mod extents;
mod tree;
mod types;

pub use tree::layout_tree;
pub use types::{Divider, PaneSlot, SplitLayout};
