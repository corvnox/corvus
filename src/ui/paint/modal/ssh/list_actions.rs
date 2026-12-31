// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH manager action button row: new/edit/duplicate/delete/connect/close.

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
    x: i32,
    btn_y: i32,
    btn_w: u32,
    btn_h: u32,
    gap: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    lang: Language,
) {
    let actions = [
        (keys::ssh::SSH_NEW, ModalHit::SshNew, 0_u8),
        (keys::ssh::SSH_EDIT, ModalHit::SshEdit, 0),
        (keys::ssh::SSH_DUPLICATE, ModalHit::SshDuplicate, 0),
        (keys::ssh::SSH_DELETE, ModalHit::SshDelete, 1),
        (keys::ssh::SSH_CONNECT, ModalHit::SshConnect, 2),
        (keys::ssh::SSH_CLOSE, ModalHit::Close, 0),
    ];
    let mut cursor = x;
    for (key, action, kind) in actions {
        let rect = Rect::new(cursor, btn_y, btn_w, btn_h);
        let (fill, fg) = match kind {
            2 => (palette.accent, palette.background),
            1 => (palette.control_bg(), palette.danger),
            _ => (palette.control_bg(), palette.fg),
        };
        controls::button(
            canvas,
            &mut fonts.small,
            rect,
            text(lang, key),
            fill,
            fg,
            5.0,
        );
        hit.modal.push((rect, action));
        cursor += btn_w as i32 + gap;
    }
}
