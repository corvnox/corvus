// SPDX-License-Identifier: GPL-3.0-or-later

//! Secondary chrome icons: overflow, split and info.

use super::chrome::{center, stroke};
use crate::geometry::Rect;
use window::ui::{Canvas, Color};

pub(crate) fn split(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32, rows: bool) {
    let (cx, cy) = center(rect);
    let size = rect.width.min(rect.height) as f32;
    let inset = (2.2 * scale).min(size * 0.3).max(1.0);
    let half = (size / 2.0 - inset).max(2.0);
    let x = cx - half;
    let y = cy - half;
    let w = half * 2.0;
    let h = half * 2.0;
    let s = stroke(scale);
    canvas.line(x, y, x + w, y, s, color);
    canvas.line(x + w, y, x + w, y + h, s, color);
    canvas.line(x + w, y + h, x, y + h, s, color);
    canvas.line(x, y + h, x, y, s, color);
    if rows {
        canvas.line(x, y + h / 2.0, x + w, y + h / 2.0, s, color);
    } else {
        canvas.line(x + w / 2.0, y, x + w / 2.0, y + h, s, color);
    }
}

pub(crate) fn info(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let r = (4.4 * scale).max(2.6);
    let pts = 16;
    for i in 0..pts {
        let a0 = i as f32 / pts as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / pts as f32 * std::f32::consts::TAU;
        canvas.line(
            cx + a0.cos() * r,
            cy + a0.sin() * r,
            cx + a1.cos() * r,
            cy + a1.sin() * r,
            stroke(scale),
            color,
        );
    }
    canvas.line(cx, cy - r * 0.45, cx, cy + r * 0.45, stroke(scale), color);
    canvas.circle(cx, cy - r * 0.78, (0.8 * scale).max(0.6), color);
}
