// SPDX-License-Identifier: GPL-3.0-or-later

//! Drop target overlay and subtle drag ghost orchestration.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::model::DragOverlay;
use crate::ui::palette::Palette;

pub(crate) fn paint(
    canvas: &mut Canvas,
    overlay: &DragOverlay,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    super::drag_shape::paint(canvas, overlay, palette, scale);
    super::drag_ghost::paint_ghost(canvas, overlay, palette, fonts, scale);
}
