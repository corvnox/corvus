// SPDX-License-Identifier: GPL-3.0-or-later

//! Semantic icons: workspace, local terminal, SSH terminal, folder and profile.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;

pub(super) fn stroke(scale: f32) -> f32 {
    (1.5 * scale).max(1.0)
}

pub(super) fn square(rect: Rect) -> Rect {
    let size = rect.width.min(rect.height);
    let x = rect.x + (rect.width - size) as i32 / 2;
    let y = rect.y + (rect.height - size) as i32 / 2;
    Rect::new(x, y, size, size)
}

pub(super) fn bbox(rect: Rect, scale: f32) -> (f32, f32, f32, f32) {
    let rect = square(rect);
    let inset = (3.2 * scale).min(rect.width as f32 * 0.3).max(1.0);
    let size = (rect.width as f32 - inset * 2.0).max(2.0);
    (rect.x as f32 + inset, rect.y as f32 + inset, size, size)
}

fn outline(canvas: &mut Canvas, color: Color, scale: f32, x: f32, y: f32, w: f32, h: f32) {
    let s = stroke(scale);
    canvas.line(x, y, x + w, y, s, color);
    canvas.line(x + w, y, x + w, y + h, s, color);
    canvas.line(x + w, y + h, x, y + h, s, color);
    canvas.line(x, y + h, x, y, s, color);
}

pub(crate) fn workspace(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (x, y, w, h) = bbox(rect, scale);
    let s = stroke(scale);
    canvas.line(x, y, x + w, y, s, color);
    canvas.line(x, y, x, y + h, s, color);
    canvas.line(x + w * 0.38, y, x + w * 0.38, y + h, s, color);
    canvas.line(x, y + h, x + w, y + h, s, color);
    canvas.line(x + w, y, x + w, y + h, s, color);
}

pub(crate) fn terminal_local(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (x, y, w, h) = bbox(rect, scale);
    outline(canvas, color, scale, x, y, w, h);
    let s = stroke(scale);
    let cx = x + w * 0.28;
    let cy = y + h * 0.40;
    let d = h * 0.16;
    canvas.line(cx - d, cy - d, cx + d, cy, s, color);
    canvas.line(cx + d, cy, cx - d, cy + d, s, color);
    canvas.line(
        x + w * 0.48,
        y + h * 0.72,
        x + w * 0.72,
        y + h * 0.72,
        s,
        color,
    );
}

pub(crate) fn terminal_ssh(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (x, y, w, h) = bbox(rect, scale);
    let s = stroke(scale);
    canvas.line(x, y + h * 0.25, x + w * 0.55, y + h * 0.25, s, color);
    canvas.line(
        x + w * 0.55,
        y + h * 0.25,
        x + w * 0.78,
        y + h * 0.05,
        s,
        color,
    );
    canvas.line(x + w * 0.78, y + h * 0.05, x + w, y + h * 0.25, s, color);
    canvas.line(x, y + h * 0.25, x, y + h * 0.85, s, color);
    canvas.line(x, y + h * 0.85, x + w, y + h * 0.85, s, color);
    canvas.line(x + w, y + h * 0.25, x + w, y + h * 0.85, s, color);
    let r = (1.1 * scale).max(0.8);
    canvas.circle(x + w * 0.25, y + h * 0.58, r, color);
    canvas.circle(x + w * 0.5, y + h * 0.58, r, color);
}
