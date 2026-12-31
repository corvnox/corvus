// SPDX-License-Identifier: GPL-3.0-or-later

//! Confirmation dialog cancel/confirm button row.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use crate::ui::paint::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    rect: Rect,
    pad: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    model: &ChromeModel,
    danger: bool,
) {
    let s = model.scale;
    let btn_h = (30.0 * s).round().max(24.0) as u32;
    let btn_w = (120.0 * s).round().max(76.0) as u32;
    let btn_y = rect.bottom() - pad - btn_h as i32;
    let cancel = Rect::new(rect.x + pad, btn_y, btn_w, btn_h);
    let yes = Rect::new(rect.right() - pad - btn_w as i32, btn_y, btn_w, btn_h);
    controls::button(
        canvas,
        &mut fonts.body,
        cancel,
        text(model.lang, keys::common::COMMON_CANCEL),
        palette.control_bg(),
        palette.fg,
        6.0,
    );
    let fill = if danger {
        palette.danger
    } else {
        palette.accent
    };
    let fg = palette.background;
    controls::button(
        canvas,
        &mut fonts.body,
        yes,
        text(model.lang, keys::common::COMMON_CONFIRM),
        fill,
        fg,
        6.0,
    );
    let _ = TextWeight::Strong;
    hit.modal.push((cancel, ModalHit::ConfirmNo));
    hit.modal.push((yes, ModalHit::ConfirmYes));
}
