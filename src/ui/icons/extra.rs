// SPDX-License-Identifier: GPL-3.0-or-later

//! Secondary chrome icons: overflow, split, info, file, menu, settings.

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

pub(crate) fn menu(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let half = (4.2 * scale).round().max(2.0);
    let w = stroke(scale);
    let gap = (2.4 * scale).round().max(1.5);
    for dy in [-gap, 0.0, gap] {
        canvas.line(cx - half, cy + dy, cx + half, cy + dy, w, color);
    }
}
pub(crate) fn settings(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let r = (4.2 * scale).max(2.6);
    let inner = (2.0 * scale).max(1.2);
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
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        canvas.line(
            cx + a.cos() * r,
            cy + a.sin() * r,
            cx + a.cos() * (r + 1.4 * scale),
            cy + a.sin() * (r + 1.4 * scale),
            stroke(scale),
            color,
        );
    }
    canvas.circle(cx, cy, inner * 0.35, color);
}
pub(crate) fn file(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (x, y, w, h) = super::kinds::bbox(rect, scale);
    let s = stroke(scale);
    let fold = w * 0.32;
    canvas.line(x, y, x + w - fold, y, s, color);
    canvas.line(x + w - fold, y, x + w, y + fold, s, color);
    canvas.line(x + w, y + fold, x + w, y + h, s, color);
    canvas.line(x + w, y + h, x, y + h, s, color);
    canvas.line(x, y + h, x, y, s, color);
    canvas.line(x + w - fold, y, x + w - fold, y + fold, s, color);
    canvas.line(x + w - fold, y + fold, x + w, y + fold, s, color);
}
