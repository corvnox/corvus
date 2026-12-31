// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation dialog cancel/confirm button row.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    rect: Rect,
    pad: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let btn_h = (30.0 * s).round().max(20.0) as u32;
    let btn_w = (120.0 * s).round().max(76.0) as u32;
    let btn_y = rect.bottom() - pad - btn_h as i32;
    let cancel = Rect::new(rect.x + pad, btn_y, btn_w, btn_h);
    let yes = Rect::new(rect.right() - pad - btn_w as i32, btn_y, btn_w, btn_h);
    controls::button(
        canvas,
        &mut fonts.body,
        cancel,
        "Cancelar",
        palette.control_bg(),
        palette.fg,
        6.0,
    );
    controls::button(
        canvas,
        &mut fonts.body,
        yes,
        "Confirmar",
        palette.accent,
        palette.background,
        6.0,
    );
    hit.modal.push((cancel, ModalHit::ConfirmNo));
    hit.modal.push((yes, ModalHit::ConfirmYes));
}
