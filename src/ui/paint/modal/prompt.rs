// SPDX-License-Identifier: GPL-3.0-or-later

//! Single-line prompt modal painting with localized buttons.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::{ChromeModel, PromptView};
use crate::ui::palette::Palette;

use super::super::controls;
use crate::ui::layout::centered_modal as centered;

/// Paints the prompt dialog with focused field and accept/cancel buttons.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &PromptView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let slide = ((1.0 - model.motion.overlay) * 6.0 * s) as i32;
    let base = centered(
        model.width,
        model.height,
        (440.0 * s).round() as u32,
        (170.0 * s).round() as u32,
    );
    let rect = Rect::new(base.x, base.y + slide, base.width, base.height);
    controls::panel(
        canvas,
        rect,
        palette.modal_bg,
        palette.border,
        (12.0 * s).max(4.0),
    );
    let pad = (16.0 * s).round().max(8.0) as i32;
    let inner_w = rect.width.saturating_sub(pad as u32 * 2);
    controls::label(
        canvas,
        &mut fonts.title,
        &view.title,
        rect.x + pad,
        rect.y + pad + 6,
        palette.fg,
        inner_w,
    );
    let field = Rect::new(
        rect.x + pad,
        rect.y + pad + (28.0 * s) as i32,
        inner_w,
        (32.0 * s).round().max(24.0) as u32,
    );
    controls::field(
        canvas,
        &mut fonts.body,
        field,
        &view.value,
        true,
        "",
        palette,
    );
    let btn_h = (28.0 * s).round().max(24.0) as u32;
    let btn_w = (100.0 * s).round().max(64.0) as u32;
    let btn_y = rect.bottom() - pad - btn_h as i32;
    let cancel = Rect::new(rect.x + pad, btn_y, btn_w, btn_h);
    let ok = Rect::new(rect.right() - pad - btn_w as i32, btn_y, btn_w, btn_h);
    controls::button(
        canvas,
        &mut fonts.body,
        cancel,
        text(model.lang, keys::common::COMMON_CANCEL),
        palette.control_bg(),
        palette.fg,
        6.0,
    );
    controls::button(
        canvas,
        &mut fonts.body,
        ok,
        text(model.lang, keys::common::COMMON_ACCEPT),
        palette.accent,
        palette.background,
        6.0,
    );
    hit.modal.push((cancel, ModalHit::PromptCancel));
    hit.modal.push((ok, ModalHit::PromptSubmit));
}
