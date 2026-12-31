// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric theme controls (opacity, radius, divider width/radius) with +/-.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::icons;
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> i32 {
    let gap = (8.0 * scale).round().max(4.0) as u32;
    let col_w = inner_w.saturating_sub(gap) / 2;
    let row_h = (26.0 * scale).round().max(24.0) as u32;
    let label_w = (104.0 * scale).round().max(64.0) as u32;
    let field_w = (58.0 * scale).round().max(42.0) as u32;
    let btn = (24.0 * scale).round().max(24.0) as u32;
    for (index, (label, value)) in view.numeric.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = rect.x + pad + col as i32 * (col_w as i32 + gap as i32);
        let row_y = y + row as i32 * (row_h as i32 + (4.0 * scale) as i32);
        let center = row_y + (row_h / 2) as i32;
        controls::label(
            canvas,
            &mut fonts.small,
            label,
            x,
            center,
            palette.muted,
            label_w.saturating_sub(4),
        );
        let field = Rect::new(x + label_w as i32, row_y, field_w, row_h);
        let focused = view.numeric_focus == Some(index);
        controls::field(canvas, &mut fonts.small, field, value, focused, "", palette);
        hit.modal.push((field, ModalHit::ThemeNumeric(index)));
        let dec = Rect::new(field.right() + 4, row_y, btn, row_h);
        let inc = Rect::new(dec.right() + 4, row_y, btn, row_h);
        for (r, is_inc) in [(dec, false), (inc, true)] {
            controls::panel(canvas, r, palette.control_bg(), palette.border, 5.0);
            if is_inc {
                icons::plus(canvas, r, palette.fg, scale);
            } else {
                icons::minus(canvas, r, palette.fg, scale);
            }
            hit.modal.push((
                r,
                if is_inc {
                    ModalHit::ThemeNumericInc(index)
                } else {
                    ModalHit::ThemeNumericDec(index)
                },
            ));
        }
    }
    y + row_h as i32 * 2 + (4.0 * scale) as i32 + (6.0 * scale) as i32
}
