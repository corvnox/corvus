// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette result rows with selection highlight and hit rects.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::PaletteView;
use crate::ui::palette::Palette;

use super::controls;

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
    for (index, (title, shortcut)) in view.items.iter().take(9).enumerate() {
        let row = Rect::new(
            rect.x + pad,
            row_y,
            rect.width.saturating_sub(pad as u32 * 2),
            row_h,
        );
        if index == view.selected {
            controls::panel(
                canvas,
                row,
                palette.sidebar_row_selected,
                palette.accent,
                (6.0 * scale).max(3.0),
            );
        }
        let y_center = row.y + (row.height / 2) as i32;
        let shortcut_w = fonts.small.measure(shortcut);
        let title_max = row.width.saturating_sub(shortcut_w + 32);
        controls::label(
            canvas,
            &mut fonts.body,
            title,
            row.x + 10,
            y_center,
            palette.fg,
            title_max,
        );
        controls::label(
            canvas,
            &mut fonts.small,
            shortcut,
            row.right() - 10 - shortcut_w as i32,
            y_center,
            palette.muted,
            shortcut_w + 4,
        );
        hit.palette_rows.push(row);
        row_y += row_h as i32;
    }
}
