// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme token rows and editable hex fields.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

/// Paints the token header and editable token field rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    mut y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    controls::label(
        canvas,
        &mut fonts.small,
        "Tokens (clic para editar, vacio = preset)",
        rect.x + pad,
        y,
        palette.muted,
        inner_w,
    );
    y += (16.0 * s) as i32;
    let row_h = (21.0 * s).round().max(14.0) as u32;
    let label_w = (150.0 * s).round().max(80.0) as u32;
    for (index, (name, value)) in view.tokens.iter().enumerate() {
        if y + row_h as i32 > rect.bottom() - pad - (58.0 * s) as i32 {
            break;
        }
        let center = y + (row_h / 2) as i32;
        controls::label(
            canvas,
            &mut fonts.small,
            name,
            rect.x + pad,
            center,
            palette.muted,
            label_w.saturating_sub(6),
        );
        let field = Rect::new(
            rect.x + pad + label_w as i32,
            y,
            inner_w.saturating_sub(label_w),
            row_h,
        );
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
        y += row_h as i32;
    }
}
