// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH edit form save/cancel buttons.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{Language, keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    content: Rect,
    btn_h: u32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    lang: Language,
) {
    let btn_w = (104.0 * scale).round().max(68.0) as u32;
    let btn_y = content.bottom() - btn_h as i32;
    let cancel = Rect::new(content.x, btn_y, btn_w, btn_h);
    let save = Rect::new(content.right() - btn_w as i32, btn_y, btn_w, btn_h);
    controls::button(
        canvas,
        &mut fonts.small,
        cancel,
        text(lang, keys::common::COMMON_CANCEL),
        palette.control_bg(),
        palette.fg,
        5.0,
    );
    controls::button(
        canvas,
        &mut fonts.small,
        save,
        text(lang, keys::common::COMMON_SAVE),
        palette.accent,
        palette.background,
        5.0,
    );
    hit.modal.push((cancel, ModalHit::SshCancel));
    hit.modal.push((save, ModalHit::SshSave));
}
