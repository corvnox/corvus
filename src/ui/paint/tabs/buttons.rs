// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar toggle and new tab corner buttons.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::palette::Palette;

use super::super::controls;

pub(super) fn paint_toggle(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32) {
    controls::panel(
        canvas,
        rect,
        palette.control_bg(),
        palette.border,
        (6.0 * s).max(3.0),
    );
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (5.0 * s).round().max(3.0);
    let gap = (3.0 * s).round().max(2.0);
    let thick = (1.4 * s).max(1.0);
    for offset in [-gap, 0.0, gap] {
        canvas.line(
            cx - half,
            cy + offset,
            cx + half,
            cy + offset,
            thick,
            palette.fg,
        );
    }
}

pub(super) fn paint_new_tab(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32) {
    controls::panel(
        canvas,
        rect,
        palette.control_bg(),
        palette.border,
        (6.0 * s).max(3.0),
    );
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (4.0 * s).round().max(2.0);
    let thick = (1.5 * s).max(1.0);
    canvas.line(cx - half, cy, cx + half, cy, thick, palette.fg);
    canvas.line(cx, cy - half, cx, cy + half, thick, palette.fg);
}
