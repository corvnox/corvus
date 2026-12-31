// SPDX-License-Identifier: GPL-3.0-or-later

//! Grouped theme token rows in a compact two-column grid.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::{ChromeModel, THEME_GROUPS, ThemeView};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

/// Paints grouped token rows and editable hex fields.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    model: &ChromeModel,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    mut y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let bottom = rect.bottom() - pad - (58.0 * s) as i32;
    let row_h = (17.0 * s).round().max(14.0) as u32;
    let header_h = (15.0 * s).round().max(12.0) as i32;
    let gap = (8.0 * s).round().max(4.0) as u32;
    let col_w = inner_w.saturating_sub(gap) / 2;
    let label_w = (112.0 * s).round().max(72.0) as u32;
    for (title, start, count) in THEME_GROUPS {
        if y + header_h + row_h as i32 > bottom {
            break;
        }
        controls::label(
            canvas,
            &mut fonts.small,
            title,
            rect.x + pad,
            y + header_h / 2,
            palette.accent,
            inner_w,
        );
        y += header_h;
        let rows = count.div_ceil(2) as u32;
        for row in 0..rows {
            if y + row_h as i32 > bottom {
                break;
            }
            for col in 0..2usize {
                let idx = row as usize * 2 + col;
                if idx >= count {
                    break;
                }
                let index = start + idx;
                let Some((name, value)) = view.tokens.get(index) else {
                    continue;
                };
                let x = rect.x + pad + col as i32 * (col_w as i32 + gap as i32);
                let center = y + (row_h / 2) as i32;
                controls::label(
                    canvas,
                    &mut fonts.small,
                    name,
                    x,
                    center,
                    palette.muted,
                    label_w.saturating_sub(4),
                );
                let field = Rect::new(x + label_w as i32, y, col_w.saturating_sub(label_w), row_h);
                controls::field(
                    canvas,
                    &mut fonts.small,
                    field,
                    value,
                    view.focus == Some(index),
                    "preset",
                    palette,
                );
                hit.modal.push((field, ModalHit::ThemeToken(index)));
            }
            y += row_h as i32;
        }
        y += (4.0 * s) as i32;
    }
}
