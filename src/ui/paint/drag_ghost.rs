// SPDX-License-Identifier: GPL-3.0-or-later

//! Subtle drag ghost label following the pointer.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::DragOverlay;
use crate::ui::palette::Palette;

use super::controls;

pub(super) fn paint_ghost(
    canvas: &mut Canvas,
    overlay: &DragOverlay,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    let Some((px, py)) = overlay.pointer else {
        return;
    };
    if overlay.label.is_empty() {
        return;
    }
    let text = controls::fit_text(&mut fonts.small, &overlay.label, (180.0 * scale) as u32);
    let width = fonts
        .small
        .measure(&text)
        .saturating_add((22.0 * scale) as u32);
    let height = (24.0 * scale).round().max(20.0) as u32;
    let x = px + (8.0 * scale) as i32;
    let y = py + (8.0 * scale) as i32;
    let rect = Rect::new(x, y, width, height);
    controls::panel(
        canvas,
        rect,
        palette.popup_bg.with_alpha(225),
        palette.drop_target_border.with_alpha(180),
        (6.0 * scale).max(3.0),
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &text,
        rect.x + (10.0 * scale) as i32,
        rect.y + (height / 2) as i32,
        palette.fg,
        width.saturating_sub((16.0 * scale) as u32),
    );
}
