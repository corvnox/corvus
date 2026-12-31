// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel error line and save/reset buttons.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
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
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    if let Some(error) = &view.error {
        controls::label(
            canvas,
            &mut fonts.small,
            error,
            rect.x + pad,
            rect.bottom() - pad - (34.0 * scale) as i32,
            palette.danger,
            inner_w,
        );
    }
    let btn_h = (28.0 * scale).round().max(18.0) as u32;
    let btn_w = (104.0 * scale).round().max(68.0) as u32;
    let btn_y = rect.bottom() - pad - btn_h as i32;
    let reset = Rect::new(rect.x + pad, btn_y, btn_w, btn_h);
    let save = Rect::new(rect.right() - pad - btn_w as i32, btn_y, btn_w, btn_h);
    controls::button(
        canvas,
        &mut fonts.body,
        reset,
        "Resetear",
        palette.control_bg(),
        palette.fg,
        6.0,
    );
    controls::button(
        canvas,
        &mut fonts.body,
        save,
        "Guardar",
        palette.accent,
        palette.background,
        6.0,
    );
    hit.modal.push((reset, ModalHit::ThemeReset));
    hit.modal.push((save, ModalHit::ThemeSave));
}
