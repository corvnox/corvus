// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane island ring fill, rounded corner masking and soft border stroke.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::palette::Palette;

use super::borders::paint_border;

pub(super) fn slip_inner(rect: Rect, border: u32, radius: u32, islands: bool) -> Rect {
    if islands {
        let corner_pad = ((radius as f64 * 0.30).ceil() as u32).max(2);
        rect.inset(border.saturating_add(corner_pad))
    } else if border > 0 {
        rect.inset(border)
    } else {
        rect
    }
}

pub(super) fn paint_pane_frame(
    canvas: &mut Canvas,
    rect: crate::geometry::Rect,
    border: u32,
    radius: u32,
    active: bool,
    islands: bool,
    palette: &Palette,
) {
    if rect.is_empty() {
        return;
    }
    if !islands {
        let color = if active {
            palette.border.mix(palette.focus, 45)
        } else {
            palette.border
        };
        paint_border(canvas, rect, border, color);
        return;
    }
    let corner_pad = ((radius as f64 * 0.30).ceil() as u32).max(2);
    let pad = border.saturating_add(corner_pad);
    if pad > 0 && rect.width > pad * 2 && rect.height > pad * 2 {
        let p = pad as i32;
        canvas.fill_rect(rect.x, rect.y, rect.width as i32, p, palette.pane_bg);
        canvas.fill_rect(
            rect.x,
            rect.bottom() - p,
            rect.width as i32,
            p,
            palette.pane_bg,
        );
        canvas.fill_rect(
            rect.x,
            rect.y + p,
            p,
            rect.height as i32 - p * 2,
            palette.pane_bg,
        );
        canvas.fill_rect(
            rect.right() - p,
            rect.y + p,
            p,
            rect.height as i32 - p * 2,
            palette.pane_bg,
        );
    }
    if radius > 0 {
        canvas.mask_rounded_corners(
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            radius,
            palette.background,
        );
    }
    if border > 0 {
        let color = if active {
            palette.border.mix(palette.focus_ring, 36)
        } else {
            palette.border.mix(palette.background, 26)
        };
        let inset = 0.5;
        canvas.rounded_rect_stroke(
            rect.x as f32 + inset,
            rect.y as f32 + inset,
            (rect.width as f32 - inset * 2.0).max(1.0),
            (rect.height as f32 - inset * 2.0).max(1.0),
            radius as f32,
            border as f32,
            color,
        );
    }
}
