// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar row status, session kind and pin shape markers.

use window::ui::{Canvas, Color};

use crate::model::pane::PaneStatus;
use crate::ui::palette::Palette;

pub(super) fn status_mark(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    status: PaneStatus,
    palette: &Palette,
    bg: Color,
    s: f32,
) {
    let r = (3.2 * s).max(2.0);
    match status {
        PaneStatus::Running => canvas.circle(cx, cy, r, palette.success),
        PaneStatus::Pending => {
            canvas.circle(cx, cy, r, palette.muted);
            canvas.circle(cx, cy, (r - (1.4 * s).max(1.0)).max(1.0), bg);
        }
        PaneStatus::Exited(_) => {
            let h = (2.4 * s).max(1.4);
            let t = (1.4 * s).max(1.0);
            canvas.line(cx - h, cy - h, cx + h, cy + h, t, palette.danger);
            canvas.line(cx - h, cy + h, cx + h, cy - h, t, palette.danger);
        }
        PaneStatus::Detached => {
            let h = (2.6 * s).max(1.6);
            let t = (1.4 * s).max(1.0);
            canvas.fill_rect(
                (cx - h) as i32,
                (cy - h) as i32,
                (h * 2.0) as i32 + 1,
                (h * 2.0) as i32 + 1,
                palette.muted,
            );
            let inner = (h * 2.0 - t * 2.0).max(1.0) as i32;
            canvas.fill_rect((cx - h + t) as i32, (cy - h + t) as i32, inner, inner, bg);
        }
    }
}

pub(super) fn kind_mark(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    kind: &str,
    palette: &Palette,
    s: f32,
) {
    let r = (3.0 * s).max(1.8);
    let t = (1.3 * s).max(1.0);
    if kind == "ssh" {
        canvas.line(cx, cy - r, cx + r, cy, t, palette.warning);
        canvas.line(cx + r, cy, cx, cy + r, t, palette.warning);
        canvas.line(cx, cy + r, cx - r, cy, t, palette.warning);
        canvas.line(cx - r, cy, cx, cy - r, t, palette.warning);
    } else {
        canvas.circle(cx, cy, r, palette.accent);
    }
}

pub(super) fn pin(canvas: &mut Canvas, cx: f32, cy: f32, palette: &Palette, s: f32) {
    let t = (1.3 * s).max(1.0);
    let r = (2.6 * s).max(1.6);
    canvas.line(cx, cy - r, cx, cy + r, t, palette.accent);
    canvas.line(cx - r, cy - r, cx + r, cy - r, t, palette.accent);
    canvas.line(
        cx - r * 0.7,
        cy + r,
        cx + r * 0.7,
        cy + r,
        t,
        palette.accent,
    );
}
