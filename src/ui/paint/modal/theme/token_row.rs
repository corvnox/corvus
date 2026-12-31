// SPDX-License-Identifier: GPL-3.0-or-later

//! One theme token cell: color swatch, name label and editable hex field.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::theme::parse_hex;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_token(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    index: usize,
    x: i32,
    y: i32,
    col_w: u32,
    row_h: u32,
    label_w: u32,
    swatch: u32,
    scale: f32,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let Some((name, value)) = view.tokens.get(index) else {
        return;
    };
    let center = y + (row_h / 2) as i32;
    let swatch_rect = Rect::new(x, center - swatch as i32 / 2, swatch, swatch);
    let color = parse_hex(value)
        .map(|rgb| window::ui::Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(palette.modal_bg);
    canvas.fill_rect(
        swatch_rect.x,
        swatch_rect.y,
        swatch as i32,
        swatch as i32,
        color,
    );
    canvas.rounded_rect_stroke(
        swatch_rect.x as f32,
        swatch_rect.y as f32,
        swatch as f32,
        swatch as f32,
        2.0,
        1.0,
        palette.border,
    );
    let label_x = x + swatch as i32 + 4;
    let name_w = label_w.saturating_sub(swatch + 4);
    controls::label(
        canvas,
        &mut fonts.small,
        name,
        label_x,
        center,
        palette.muted,
        name_w,
    );
    let field_x = label_x + name_w as i32;
    let field_w = (x + col_w as i32 - field_x).max(0) as u32;
    if field_w > 8 {
        let field = Rect::new(field_x, y, field_w, row_h);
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
    let _ = scale;
}
