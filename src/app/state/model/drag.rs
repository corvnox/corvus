// SPDX-License-Identifier: GPL-3.0-or-later

//! Active divider and sidebar resize drag state.

use crate::geometry::Rect;
use crate::model::ids::SplitId;
use crate::model::split::Axis;

/// Active chrome drag state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragState {
    /// Split divider being resized.
    Divider {
        /// Split being resized.
        split: SplitId,
        /// Full split area used for ratio math.
        area: Rect,
        /// Split orientation.
        axis: Axis,
    },
    /// Sidebar right border being resized.
    Sidebar {
        /// Pointer x where the drag started.
        start_x: f64,
        /// Logical sidebar width at drag start.
        start_width: u32,
    },
}
