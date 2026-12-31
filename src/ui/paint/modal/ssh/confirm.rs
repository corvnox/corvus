// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH connect confirmation painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{Language, format, keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::SshConfirmView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

/// Paints the strict SSH connect confirmation with argv preview.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SshConfirmView,
    content: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    lang: Language,
) {
    let pad_x = content.x;
    let mut y = content.y + (12.0 * scale) as i32;
    controls::label(
        canvas,
        &mut fonts.title,
        &format(lang, keys::ssh::SSH_CONFIRM_TITLE, &[("name", &view.name)]),
        pad_x,
        y,
        palette.fg,
        content.width,
    );
    y += (24.0 * scale) as i32;
    controls::label(
        canvas,
        &mut fonts.body,
        &view.destination,
        pad_x,
        y,
        palette.muted,
        content.width,
    );
    y += (22.0 * scale) as i32;
    for line in controls::wrap_lines(&mut fonts.small, &view.preview, content.width)
        .into_iter()
        .take(5)
    {
        controls::label(
            canvas,
            &mut fonts.small,
            &line,
            pad_x,
            y,
            palette.warning,
            content.width,
        );
        y += (15.0 * scale) as i32;
    }
    y += (6.0 * scale) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        text(lang, keys::ssh::SSH_CONFIRM_NOTE),
        pad_x,
        y,
        palette.muted,
        content.width,
    );
    let btn_h = (28.0 * scale).round().max(24.0) as u32;
    let btn_w = (120.0 * scale).round().max(76.0) as u32;
    let btn_y = content.bottom() - btn_h as i32;
    let cancel = Rect::new(content.x, btn_y, btn_w, btn_h);
    let ok = Rect::new(content.right() - btn_w as i32, btn_y, btn_w, btn_h);
    controls::button(
        canvas,
        &mut fonts.body,
        cancel,
        text(lang, keys::common::COMMON_CANCEL),
        palette.control_bg(),
        palette.fg,
        5.0,
    );
    controls::button(
        canvas,
        &mut fonts.body,
        ok,
        text(lang, keys::ssh::SSH_CONNECT),
        palette.accent,
        palette.background,
        5.0,
    );
    hit.modal.push((cancel, ModalHit::SshConfirmNo));
    hit.modal.push((ok, ModalHit::SshConfirmYes));
}
