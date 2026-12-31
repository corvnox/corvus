// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane border frames and divider hit expansion.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::split::Axis;

/// Expands a divider rectangle to the configured hit-test thickness.
pub(super) fn expand_hit(rect: Rect, axis: Axis, hit_px: i32) -> Rect {
    let hit_px = hit_px.max(2);
    match axis {
        Axis::Columns => {
            let extra = (hit_px - rect.width as i32).max(0);
            Rect::new(
                rect.x - extra / 2,
                rect.y,
                rect.width + extra as u32,
                rect.height,
            )
        }
        Axis::Rows => {
            let extra = (hit_px - rect.height as i32).max(0);
            Rect::new(
                rect.x,
                rect.y - extra / 2,
                rect.width,
                rect.height + extra as u32,
            )
        }
    }
}

/// Paints a rectangular border frame inside the pane outer rectangle.
pub(super) fn paint_border(canvas: &mut Canvas, rect: Rect, width: u32, color: Color) {
    if width == 0 || rect.is_empty() {
        return;
    }
    let w = width.min(rect.width / 2).max(1);
    let h = width.min(rect.height / 2).max(1);
    canvas.fill_rect(rect.x, rect.y, rect.width as i32, h as i32, color);
    canvas.fill_rect(
        rect.x,
        rect.bottom() - h as i32,
        rect.width as i32,
        h as i32,
        color,
    );
    let body_y = rect.y + h as i32;
    let body_h = rect.height.saturating_sub(h * 2) as i32;
    if body_h > 0 {
        canvas.fill_rect(rect.x, body_y, w as i32, body_h, color);
        canvas.fill_rect(rect.right() - w as i32, body_y, w as i32, body_h, color);
    }
}
