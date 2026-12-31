// SPDX-License-Identifier: GPL-3.0-or-later

//! New terminal tab corner button.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::icons;
use crate::ui::palette::Palette;

use super::super::controls;

pub(crate) fn paint_new_tab(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    s: f32,
    hovered: bool,
    pressed: bool,
) {
    let fill = if pressed {
        palette.pressed_overlay
    } else if hovered {
        palette.hover_overlay
    } else {
        palette.control_bg()
    };
    controls::panel(canvas, rect, fill, palette.border, (6.0 * s).max(3.0));
    icons::plus(canvas, rect, palette.fg, s);
}
