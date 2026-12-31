// SPDX-License-Identifier: GPL-3.0-or-later

//! Drop target overlay painting for drag and drop feedback.

use window::ui::Canvas;

use crate::ui::model::{DragOverlay, DragOverlayKind};
use crate::ui::palette::Palette;

pub(crate) fn paint(canvas: &mut Canvas, overlay: &DragOverlay, palette: &Palette, scale: f32) {
    let rect = overlay.rect;
    if rect.is_empty() {
        return;
    }
    let border = palette.drop_target_border;
    match overlay.kind {
        DragOverlayKind::InsertVertical | DragOverlayKind::InsertHorizontal => {
            let min = (2.0 * scale).round().max(2.0) as u32;
            let w = rect.width.max(min);
            let h = rect.height.max(min);
            canvas.fill_rect(rect.x, rect.y, w as i32, h as i32, border);
        }
        _ => {
            let radius = (8.0 * scale).max(4.0);
            canvas.rounded_rect(
                rect.x as f32,
                rect.y as f32,
                rect.width as f32,
                rect.height as f32,
                radius,
                palette.drop_target.with_alpha(170),
            );
            canvas.rounded_rect_stroke(
                rect.x as f32 + 1.0,
                rect.y as f32 + 1.0,
                (rect.width as f32 - 2.0).max(1.0),
                (rect.height as f32 - 2.0).max(1.0),
                radius,
                (2.0 * scale).max(1.0),
                border,
            );
        }
    }
}
