// SPDX-License-Identifier: GPL-3.0-or-later

//! Split tree nodes, directions and ratio clamping.

use crate::model::ids::{PaneId, SplitId};

/// Minimum usable ratio for a split child.
pub const MIN_RATIO: f32 = 0.08;
/// Maximum usable ratio for a split child.
pub const MAX_RATIO: f32 = 0.92;
/// Maximum split tree depth accepted from persisted state.
pub const MAX_SPLIT_DEPTH: usize = 64;

/// Direction of a split's two children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Children placed side by side (divider vertical).
    Columns,
    /// Children stacked top to bottom (divider horizontal).
    Rows,
}

/// One split with a clamped ratio between its two children.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitNode {
    /// Stable split identifier within a pane tree.
    pub id: SplitId,
    /// Split orientation.
    pub axis: Axis,
    /// Share of space given to `first` (`MIN_RATIO..=MAX_RATIO`).
    pub ratio: f32,
    /// First (left or top) child.
    pub first: Box<PaneNode>,
    /// Second (right or bottom) child.
    pub second: Box<PaneNode>,
}

/// Recursive pane tree node.
#[derive(Clone, Debug, PartialEq)]
pub enum PaneNode {
    /// Terminal leaf pane.
    Leaf(PaneId),
    /// Directional split of two subtrees.
    Split(SplitNode),
}

/// Clamps a ratio into the accepted model range, replacing non-finite values.
#[must_use]
pub fn clamp_ratio(ratio: f32) -> f32 {
    if ratio.is_finite() {
        ratio.clamp(MIN_RATIO, MAX_RATIO)
    } else {
        0.5
    }
}
