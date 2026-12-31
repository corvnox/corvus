// SPDX-License-Identifier: GPL-3.0-or-later

//! Horizontal edge fade strips for scrollable bars.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;

/// Paints a subtle fade toward the bar background at one edge.
pub(crate) fn paint(canvas: &mut Canvas, rect: Rect, color: Color, left: bool, s: f32) {
    let w = (10.0 * s).round().max(4.0) as i32;
    for i in 0..w {
        let alpha = ((w - i) * 200 / w) as u8;
        let x = if left {
            rect.x + i
        } else {
            rect.right() - 1 - i
        };
        canvas.fill_rect(x, rect.y, 1, rect.height as i32, color.with_alpha(alpha));
    }
}
