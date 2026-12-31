// SPDX-License-Identifier: GPL-3.0-or-later

//! Free split tree model: binary splits with draggable ratios and layout.

mod drag;
mod error;
mod layout;
mod mutate;
mod node;
mod tree;

pub use drag::{ratio_bounds, ratio_for_pointer};
pub use error::SplitError;
pub use layout::{Divider, PaneSlot, SplitLayout, layout_tree};
pub use node::{Axis, MAX_RATIO, MAX_SPLIT_DEPTH, MIN_RATIO, PaneNode, SplitNode, clamp_ratio};
pub use tree::PaneTree;

#[cfg(test)]
mod tests;
