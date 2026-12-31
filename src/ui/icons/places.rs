// SPDX-License-Identifier: GPL-3.0-or-later

//! Folder and profile vector icons.

use super::kinds::{bbox, stroke};
use crate::geometry::Rect;
use window::ui::{Canvas, Color};

pub(crate) fn folder(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (x, y, w, h) = bbox(rect, scale);
    let s = stroke(scale);
    let top = y + h * 0.18;
    let tab = w * 0.38;
    canvas.line(x, top, x + tab, top, s, color);
    canvas.line(x + tab, top, x + tab + w * 0.12, y, s, color);
    canvas.line(x + tab + w * 0.12, y, x + w, y, s, color);
    canvas.line(x + w, y, x + w, y + h, s, color);
    canvas.line(x + w, y + h, x, y + h, s, color);
    canvas.line(x, y + h, x, top, s, color);
}

pub(crate) fn profile(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let r = (2.2 * scale).max(1.4);
    for i in 0..12 {
        let a0 = i as f32 / 12.0 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / 12.0 * std::f32::consts::TAU;
        let dy = -3.2 * scale;
        let rr = (3.2 * scale).max(2.0);
        canvas.line(
            cx + a0.cos() * r,
            cy + dy + a0.sin() * r,
            cx + a1.cos() * r,
            cy + dy + a1.sin() * r,
            stroke(scale),
            color,
        );
        let _ = rr;
    }
    let s = stroke(scale);
    let y = cy + (2.6 * scale);
    canvas.line(cx - 3.6 * scale, y, cx + 3.6 * scale, y, s, color);
    canvas.line(
        cx - 3.6 * scale,
        y,
        cx - 2.4 * scale,
        y + 2.0 * scale,
        s,
        color,
    );
    canvas.line(
        cx + 3.6 * scale,
        y,
        cx + 2.4 * scale,
        y + 2.0 * scale,
        s,
        color,
    );
}
