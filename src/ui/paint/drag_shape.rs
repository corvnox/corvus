// SPDX-License-Identifier: GPL-3.0-or-later

//! Drop target overlay shapes: insertion lines and highlighted zones.

use window::ui::Canvas;

use crate::ui::model::{DragOverlay, DragOverlayKind};
use crate::ui::palette::Palette;

pub(crate) fn paint(canvas: &mut Canvas, overlay: &DragOverlay, palette: &Palette, scale: f32) {
    let rect = overlay.rect;
    let border = palette.drop_target_border;
    if rect.is_empty() {
        return;
    }
    match overlay.kind {
        DragOverlayKind::InsertVertical | DragOverlayKind::InsertHorizontal => {
            let vertical = overlay.kind == DragOverlayKind::InsertVertical;
            let thick = (3.0 * scale).round().max(2.0) as i32;
            let pad = (2.0 * scale).round().max(1.0) as i32;
            let (x, y, w, h) = if vertical {
                (
                    rect.x - thick / 2,
                    rect.y - pad,
                    thick,
                    rect.height as i32 + pad * 2,
                )
            } else {
                (
                    rect.x - pad,
                    rect.y - thick / 2,
                    rect.width as i32 + pad * 2,
                    thick,
                )
            };
            canvas.fill_rect(x, y, w, h, border);
            let glow = border.with_alpha(60);
            if vertical {
                canvas.fill_rect(x - 1, y, 1, h, glow);
                canvas.fill_rect(x + w, y, 1, h, glow);
            } else {
                canvas.fill_rect(x, y - 1, w, 1, glow);
                canvas.fill_rect(x, y + h, w, 1, glow);
            }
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
            if rect.width > (20.0 * scale) as u32 && rect.height > (20.0 * scale) as u32 {
                let cross = (6.0 * scale).max(3.0) as i32;
                let cx = rect.x + rect.width as i32 / 2;
                let cy = rect.y + rect.height as i32 / 2;
                let t = (1.5 * scale).max(1.0);
                if matches!(
                    overlay.kind,
                    DragOverlayKind::Highlight | DragOverlayKind::PaneCenter
                ) {
                    canvas.line(
                        (cx - cross) as f32,
                        cy as f32,
                        (cx + cross) as f32,
                        cy as f32,
                        t,
                        border,
                    );
                    canvas.line(
                        cx as f32,
                        (cy - cross) as f32,
                        cx as f32,
                        (cy + cross) as f32,
                        t,
                        border,
                    );
                }
            }
        }
    }
}
