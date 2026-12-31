// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout result types for split panes and dividers.

use crate::geometry::Rect;
use crate::model::ids::{PaneId, SplitId};

/// Computed rectangle for one leaf pane (unzoomed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaneSlot {
    /// Leaf pane identifier.
    pub pane: PaneId,
    /// Outer pane rectangle.
    pub rect: Rect,
}

/// Draggable divider between the two children of a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divider {
    /// Split identifier this divider resizes.
    pub split: SplitId,
    /// Split orientation.
    pub axis: super::super::node::Axis,
    /// Full rectangle allocated to the split (used for drag ratios).
    pub area: Rect,
    /// Hit/visible rectangle of the divider strip.
    pub rect: Rect,
}

/// Layout result for a pane tree at a given area.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SplitLayout {
    /// Leaf pane slots in deterministic order.
    pub slots: Vec<PaneSlot>,
    /// Dividers in traversal order.
    pub dividers: Vec<Divider>,
}
