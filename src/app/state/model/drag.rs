// SPDX-License-Identifier: GPL-3.0-or-later

//! Active divider drag state.

use crate::geometry::Rect;
use crate::model::ids::SplitId;
use crate::model::split::Axis;

/// Active divider drag state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragState {
    /// Split being resized.
    pub split: SplitId,
    /// Full split area used for ratio math.
    pub area: Rect,
    /// Split orientation.
    pub axis: Axis,
}
