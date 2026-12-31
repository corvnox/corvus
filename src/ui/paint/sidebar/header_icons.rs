// SPDX-License-Identifier: GPL-3.0-or-later

//! Icon glyphs and hover backgrounds for workspace section header actions.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::paint::controls;
use crate::ui::palette::Palette;
pub(super) fn hover_bg(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32, hovered: bool) {
    if hovered {
        controls::panel(
            canvas,
            rect,
            palette.hover_overlay,
            Color::TRANSPARENT,
            (6.0 * s).max(3.0),
        );
    }
}

pub(super) fn paint_plus(canvas: &mut Canvas, rect: Rect, s: f32, color: window::ui::Color) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (3.5 * s).round().max(2.0);
    let thick = (1.3 * s).max(1.0);
    canvas.line(cx - half, cy, cx + half, cy, thick, color);
    canvas.line(cx, cy - half, cx, cy + half, thick, color);
}

pub(super) fn paint_new_workspace(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32) {
    paint_plus(canvas, rect, s, palette.accent);
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    canvas.circle(
        cx - (4.0 * s).max(2.5),
        cy,
        (1.4 * s).max(1.0),
        palette.accent,
    );
}

pub(super) fn paint_toggle_all(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32) {
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (4.0 * s).round().max(2.0);
    let thick = (1.3 * s).max(1.0);
    let dy = (2.2 * s).max(1.4);
    for offset in [-dy, dy] {
        canvas.line(
            cx - half,
            cy + offset - dy / 2.0,
            cx,
            cy + offset + dy / 2.0,
            thick,
            palette.muted,
        );
        canvas.line(
            cx,
            cy + offset + dy / 2.0,
            cx + half,
            cy + offset - dy / 2.0,
            thick,
            palette.muted,
        );
    }
}
