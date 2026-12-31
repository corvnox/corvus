// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab close button cross drawing.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;

pub(super) fn paint_close(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (3.2 * scale).round().max(2.0);
    let thick = (1.3 * scale).max(1.0);
    canvas.line(cx - half, cy - half, cx + half, cy + half, thick, color);
    canvas.line(cx - half, cy + half, cx + half, cy - half, thick, color);
}
