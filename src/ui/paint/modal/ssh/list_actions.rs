// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH manager action button row: new/edit/duplicate/delete/connect/close.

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
    x: i32,
    btn_y: i32,
    btn_w: u32,
    btn_h: u32,
    gap: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let actions = [
        ("Nuevo", ModalHit::SshNew, 0_u8),
        ("Editar", ModalHit::SshEdit, 0),
        ("Duplicar", ModalHit::SshDuplicate, 0),
        ("Eliminar", ModalHit::SshDelete, 1),
        ("Conectar", ModalHit::SshConnect, 2),
        ("Cerrar", ModalHit::Close, 0),
    ];
    let mut cursor = x;
    for (label, action, kind) in actions {
        let rect = Rect::new(cursor, btn_y, btn_w, btn_h);
        let (fill, fg) = match kind {
            2 => (palette.accent, palette.background),
            1 => (palette.control_bg(), palette.danger),
            _ => (palette.control_bg(), palette.fg),
        };
        controls::button(canvas, &mut fonts.small, rect, label, fill, fg, 5.0);
        hit.modal.push((rect, action));
        cursor += btn_w as i32 + gap;
    }
}
