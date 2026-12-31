// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane drop-zone overlay rectangles.

use crate::app::drag::DropZone;
use crate::geometry::Rect;
use crate::ui::model::DragOverlayKind;

pub(super) fn pane_zone(rect: Rect, zone: DropZone) -> (Rect, DragOverlayKind) {
    let half_w = rect.width / 2;
    let half_h = rect.height / 2;
    match zone {
        DropZone::Left => (
            Rect::new(rect.x, rect.y, half_w, rect.height),
            DragOverlayKind::PaneLeft,
        ),
        DropZone::Right => (
            Rect::new(
                rect.x + half_w as i32,
                rect.y,
                rect.width - half_w,
                rect.height,
            ),
            DragOverlayKind::PaneRight,
        ),
        DropZone::Top => (
            Rect::new(rect.x, rect.y, rect.width, half_h),
            DragOverlayKind::PaneTop,
        ),
        DropZone::Bottom => (
            Rect::new(
                rect.x,
                rect.y + half_h as i32,
                rect.width,
                rect.height - half_h,
            ),
            DragOverlayKind::PaneBottom,
        ),
        DropZone::Center => (rect.inset(12), DragOverlayKind::PaneCenter),
    }
}
