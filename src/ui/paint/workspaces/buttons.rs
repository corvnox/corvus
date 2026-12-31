// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace bar corner controls: sidebar toggle, new workspace and SSH.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

fn hover_panel(canvas: &mut Canvas, palette: &Palette, rect: Rect, hovered: bool, s: f32) {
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

pub(super) fn paint_toggle(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    s: f32,
    hovered: bool,
) {
    hover_panel(canvas, palette, rect, hovered, s);
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (5.0 * s).round().max(3.0);
    let gap = (3.0 * s).round().max(2.0);
    let thick = (1.3 * s).max(1.0);
    for offset in [-gap, 0.0, gap] {
        canvas.line(
            cx - half,
            cy + offset,
            cx + half,
            cy + offset,
            thick,
            if hovered { palette.fg } else { palette.muted },
        );
    }
}

pub(super) fn paint_plus(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    s: f32,
    hovered: bool,
) {
    hover_panel(canvas, palette, rect, hovered, s);
    let cx = rect.x as f32 + rect.width as f32 / 2.0;
    let cy = rect.y as f32 + rect.height as f32 / 2.0;
    let half = (4.0 * s).round().max(2.0);
    let thick = (1.4 * s).max(1.0);
    let color = if hovered { palette.fg } else { palette.muted };
    canvas.line(cx - half, cy, cx + half, cy, thick, color);
    canvas.line(cx, cy - half, cx, cy + half, thick, color);
}
