// SPDX-License-Identifier: GPL-3.0-or-later

//! ANSI 16-color palette rows with swatches and editable hex fields.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::theme::parse_hex;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::{ChromeModel, ThemeView};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    area: Rect,
    mut y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    model: &ChromeModel,
) -> i32 {
    let s = model.scale;
    let header_h = (24.0 * s).round().max(24.0) as i32;
    let row_h = (24.0 * s).round().max(24.0) as u32;
    if y + header_h > area.y && y < area.bottom() {
        controls::label(
            canvas,
            &mut fonts.small,
            &view.ansi_title,
            area.x,
            y + header_h / 2,
            palette.accent,
            area.width,
        );
    }
    y += header_h;
    let gap = (8.0 * s).round().max(4.0) as u32;
    let col_w = area.width.saturating_sub(gap) / 2;
    let label_w = (110.0 * s).round().max(64.0) as u32;
    let swatch = (10.0 * s).round().max(6.0) as u32;
    for index in 0..view.ansi.len() {
        let col = index % 2;
        let row = index / 2;
        let row_top = y + row as i32 * row_h as i32;
        if row_top + row_h as i32 <= area.y || row_top >= area.bottom() {
            continue;
        }
        let x = area.x + col as i32 * (col_w as i32 + gap as i32);
        let Some((name, value)) = view.ansi.get(index) else {
            continue;
        };
        let center = row_top + (row_h / 2) as i32;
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
            let field = Rect::new(field_x, row_top, field_w, row_h);
            controls::field(
                canvas,
                &mut fonts.small,
                field,
                value,
                view.ansi_focus == Some(index),
                "preset",
                palette,
            );
            hit.modal.push((field, ModalHit::ThemeAnsi(index)));
        }
    }
    y + 8 * row_h as i32 + (6.0 * s) as i32
}
