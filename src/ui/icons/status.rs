// SPDX-License-Identifier: GPL-3.0-or-later

//! Status and badge icons: attention, progress, pin and pane status shapes.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::pane::PaneStatus;
use crate::ui::palette::Palette;

fn stroke(scale: f32) -> f32 {
    (1.5 * scale).max(1.0)
}

pub(crate) fn attention(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let r = (4.6 * scale).max(2.8);
    let s = stroke(scale);
    canvas.line(cx, cy - r, cx + r, cy + r * 0.8, s, color);
    canvas.line(cx + r, cy + r * 0.8, cx - r, cy + r * 0.8, s, color);
    canvas.line(cx - r, cy + r * 0.8, cx, cy - r, s, color);
    canvas.line(cx, cy - r * 0.35, cx, cy + r * 0.25, s, color);
    canvas.circle(cx, cy + r * 0.52, (0.8 * scale).max(0.6), color);
}

pub(crate) fn progress(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let r = (4.0 * scale).max(2.4);
    let pts = 14;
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
    canvas.circle(cx, cy, (1.3 * scale).max(1.0), color);
}

pub(crate) fn pin(canvas: &mut Canvas, rect: Rect, color: Color, scale: f32) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let s = stroke(scale);
    let r = (3.0 * scale).max(1.8);
    canvas.line(cx, cy - r, cx, cy + r * 0.6, s, color);
    canvas.line(cx - r, cy - r, cx + r, cy - r, s, color);
    canvas.line(
        cx - r * 0.7,
        cy + r * 0.2,
        cx + r * 0.7,
        cy + r * 0.2,
        s,
        color,
    );
    canvas.line(cx, cy + r * 0.6, cx, cy + r * 1.4, s, color);
}

pub(crate) fn status_shape(
    canvas: &mut Canvas,
    rect: Rect,
    status: PaneStatus,
    palette: &Palette,
    scale: f32,
) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let r = (3.0 * scale).max(1.8);
    match status {
        PaneStatus::Running => canvas.circle(cx, cy, r, palette.success),
        PaneStatus::Pending => {
            let s = stroke(scale);
            let d = r * 0.8;
            canvas.line(cx - d, cy - d, cx + d, cy - d, s, palette.muted);
            canvas.line(cx + d, cy - d, cx + d, cy + d, s, palette.muted);
            canvas.line(cx + d, cy + d, cx - d, cy + d, s, palette.muted);
            canvas.line(cx - d, cy + d, cx - d, cy - d, s, palette.muted);
        }
        PaneStatus::Exited(_) => {
            let d = r * 0.85;
            let s = stroke(scale);
            canvas.line(cx - d, cy - d, cx + d, cy + d, s, palette.danger);
            canvas.line(cx - d, cy + d, cx + d, cy - d, s, palette.danger);
        }
        PaneStatus::Detached => {
            let d = r * 0.8;
            let s = stroke(scale);
            canvas.line(cx - d, cy, cx - d * 0.2, cy - d, s, palette.muted);
            canvas.line(cx - d * 0.2, cy - d, cx + d, cy, s, palette.muted);
            canvas.line(cx + d, cy, cx - d * 0.2, cy + d, s, palette.muted);
            canvas.line(cx - d * 0.2, cy + d, cx - d, cy, s, palette.muted);
        }
    }
}
