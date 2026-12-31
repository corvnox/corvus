// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar row focus ring, attention icon and progress bar.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::icons;
use crate::ui::palette::Palette;

pub(super) fn focus(canvas: &mut Canvas, rect: Rect, palette: &Palette, s: f32) {
    let inset = (1.0 * s).round().max(1.0);
    canvas.rounded_rect_stroke(
        rect.x as f32 + inset,
        rect.y as f32 + inset,
        (rect.width as f32 - inset * 2.0).max(1.0),
        (rect.height as f32 - inset * 2.0).max(1.0),
        (4.0 * s).max(2.0),
        (2.0 * s).max(1.0),
        palette.focus_ring,
    );
}

pub(super) fn attention(canvas: &mut Canvas, cx: f32, cy: f32, palette: &Palette, s: f32) {
    let size = (11.0 * s).round().max(8.0) as u32;
    let rect = Rect::new(
        (cx - size as f32 / 2.0) as i32,
        (cy - size as f32 / 2.0) as i32,
        size,
        size,
    );
    icons::attention(canvas, rect, palette.attention, s);
}

pub(super) fn progress(canvas: &mut Canvas, rect: Rect, value: u8, palette: &Palette, s: f32) {
    let inset = (8.0 * s).round().max(4.0) as i32;
    let x = rect.x + inset;
    let w = rect.width.saturating_sub((inset * 2).max(0) as u32);
    if w == 0 {
        return;
    }
    let y = rect.bottom() - (3.0 * s).round().max(2.0) as i32;
    let h = (2.0 * s).round().max(1.0) as i32;
    let filled = (w * u32::from(value.min(100)) / 100) as i32;
    canvas.fill_rect(x, y, w as i32, h, palette.border);
    canvas.fill_rect(x, y, filled, h, palette.progress);
    let icon_size = (9.0 * s).round().max(7.0) as u32;
    icons::progress(
        canvas,
        Rect::new(x, y - icon_size as i32 - 2, icon_size, icon_size),
        palette.progress,
        s,
    );
}
