// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace bar corner controls: sidebar toggle and new workspace.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::icons;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

fn hover_panel(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    active: bool,
    pressed: bool,
    s: f32,
) {
    if active || pressed {
        controls::panel(
            canvas,
            rect,
            if pressed {
                palette.pressed_overlay
            } else {
                palette.hover_overlay
            },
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
    pressed: bool,
) {
    hover_panel(canvas, palette, rect, hovered, pressed, s);
    let color = if hovered || pressed {
        palette.fg
    } else {
        palette.muted
    };
    icons::collapse(canvas, rect, color, s);
}

pub(super) fn paint_plus(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    s: f32,
    hovered: bool,
    pressed: bool,
) {
    hover_panel(canvas, palette, rect, hovered, pressed, s);
    let color = if hovered || pressed {
        palette.fg
    } else {
        palette.muted
    };
    icons::plus(canvas, rect, color, s);
}
