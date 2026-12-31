// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome control icons: close, chevron, search, plus, collapse, more, split.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;

pub(super) fn stroke(scale: f32) -> f32 {
    (1.5 * scale).max(1.0)
}

pub(super) fn center(rect: Rect) -> (f32, f32) {
    (
        rect.x as f32 + rect.width as f32 / 2.0,
        rect.y as f32 + rect.height as f32 / 2.0,
    )
}

pub(crate) fn close(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let half = (3.4 * scale).round().max(2.0);
    let w = stroke(scale);
    canvas.line(cx - half, cy - half, cx + half, cy + half, w, color);
    canvas.line(cx - half, cy + half, cx + half, cy - half, w, color);
}

/// Chevron interpolated from right (phase 0) to down (phase 1).
pub(crate) fn chevron(canvas: &mut Canvas, rect: Rect, color: Color, phase: f32, scale: f32) {
    let size = rect.width.min(rect.height) as f32;
    let cx = rect.x as f32 + size / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (4.0 * scale).round().max(2.0);
    let angle = std::f32::consts::FRAC_PI_2 * (1.0 - phase.clamp(0.0, 1.0));
    let (s, c) = angle.sin_cos();
    let (ax, ay) = (-half * c, -half * s);
    let w = stroke(scale);
    canvas.line(cx + ax, cy + ay, cx + half * 0.0, cy, w, color);
    canvas.line(cx, cy, cx - ax, cy - ay, w, color);
}

pub(crate) fn search(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let r = (4.2 * scale).max(2.4);
    let pts = 16;
    for i in 0..pts {
        let a0 = i as f32 / pts as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / pts as f32 * std::f32::consts::TAU;
        canvas.line(
            cx - r * 0.4 + a0.cos() * r,
            cy - r * 0.4 + a0.sin() * r,
            cx - r * 0.4 + a1.cos() * r,
            cy - r * 0.4 + a1.sin() * r,
            stroke(scale),
            color,
        );
    }
    canvas.line(
        cx + r * 0.5,
        cy + r * 0.5,
        cx + r * 1.3,
        cy + r * 1.3,
        stroke(scale),
        color,
    );
}

pub(crate) fn plus(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let half = (4.0 * scale).round().max(2.0);
    let w = stroke(scale);
    canvas.line(cx - half, cy, cx + half, cy, w, color);
    canvas.line(cx, cy - half, cx, cy + half, w, color);
}

pub(crate) fn collapse(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let half = (4.0 * scale).round().max(2.0);
    let w = stroke(scale);
    canvas.line(cx - half, cy - half, cx + half, cy - half, w, color);
    canvas.line(cx - half, cy + half, cx + half, cy + half, w, color);
    canvas.line(cx - half, cy - half, cx, cy, w, color);
    canvas.line(cx, cy, cx - half, cy + half, w, color);
    canvas.line(cx + half, cy - half, cx, cy, w, color);
    canvas.line(cx, cy, cx + half, cy + half, w, color);
}

pub(crate) fn minus(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let (cx, cy) = center(rect);
    let half = (4.0 * scale).round().max(2.0);
    canvas.line(cx - half, cy, cx + half, cy, stroke(scale), color);
}
