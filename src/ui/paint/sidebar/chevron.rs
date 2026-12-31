// SPDX-License-Identifier: GPL-3.0-or-later

//! Collapsible section chevron drawing.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;

/// Draws an expanded (down) or collapsed (right) chevron inside `rect`.
pub(super) fn paint(canvas: &mut Canvas, rect: Rect, color: Color, expanded: bool, scale: f32) {
    let cx = rect.x as f32 + (8.0 * scale).round().max(5.0);
    let cy = rect.y as f32 + (rect.height as f32) / 2.0;
    let half = (3.0 * scale).round().max(2.0);
    let thick = (1.4 * scale).max(1.0);
    if expanded {
        canvas.line(
            cx - half,
            cy - half / 2.0,
            cx + half,
            cy - half / 2.0,
            thick,
            color,
        );
        canvas.line(cx - half, cy - half / 2.0, cx, cy + half, thick, color);
        canvas.line(cx + half, cy - half / 2.0, cx, cy + half, thick, color);
    } else {
        canvas.line(cx - half / 2.0, cy - half, cx + half, cy, thick, color);
        canvas.line(cx - half / 2.0, cy + half, cx + half, cy, thick, color);
    }
}
