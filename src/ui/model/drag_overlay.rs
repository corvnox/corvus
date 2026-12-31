// SPDX-License-Identifier: GPL-3.0-or-later

//! Drop target overlay geometry and kind painted above chrome.

use crate::geometry::Rect;

/// Visual kind of a drag/drop target overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DragOverlayKind {
    InsertVertical,
    InsertHorizontal,
    Highlight,
    PaneLeft,
    PaneRight,
    PaneTop,
    PaneBottom,
    PaneCenter,
}

/// Painted drop target overlay rectangle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragOverlay {
    /// Overlay rectangle in physical pixels.
    pub rect: Rect,
    /// Overlay drawing style.
    pub kind: DragOverlayKind,
    /// Pointer position for the drag ghost.
    pub pointer: Option<(i32, i32)>,
    /// Short localized ghost label.
    pub label: String,
}
