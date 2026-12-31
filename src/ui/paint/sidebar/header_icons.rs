// SPDX-License-Identifier: GPL-3.0-or-later

//! Vector icons and hover/pressed backgrounds for sidebar header actions.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::icons;
use crate::ui::paint::controls;
use crate::ui::palette::Palette;

pub(super) fn hover_bg(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    s: f32,
    hovered: bool,
    pressed: bool,
) {
    if pressed || hovered {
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

pub(super) fn paint_plus(canvas: &mut Canvas, rect: Rect, s: f32, color: Color) {
    icons::plus(canvas, rect, color, s);
}

pub(super) fn paint_new_workspace(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32) {
    icons::workspace(canvas, rect, palette.accent, s);
}

pub(super) fn paint_toggle_all(canvas: &mut Canvas, palette: &Palette, rect: Rect, s: f32) {
    icons::collapse(canvas, rect, palette.muted, s);
}
