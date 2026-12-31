// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette result rows with scroll window and selection display.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::PaletteView;
use crate::ui::palette::Palette;

use super::palette_row::paint_row;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &PaletteView,
    rect: Rect,
    mut row_y: i32,
    row_h: u32,
    pad: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    let visible = 8usize;
    let offset = view.selected.saturating_sub(visible.saturating_sub(1));
    hit.palette_offset = offset;
    for (slot, item) in view.items.iter().enumerate().skip(offset).take(visible) {
        let row = Rect::new(
            rect.x + pad,
            row_y,
            rect.width.saturating_sub(pad as u32 * 2),
            row_h,
        );
        let painted = paint_row(
            canvas,
            item,
            row,
            slot == view.selected,
            palette,
            fonts,
            scale,
        );
        hit.palette_rows.push(painted);
        row_y += row_h as i32;
    }
}
