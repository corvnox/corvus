// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH profile edit form painting with scroll window and field focus ring.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{Language, format, keys};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::SshEditView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

/// Paints the edit form fields and save/cancel buttons.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    edit: &SshEditView,
    content: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    lang: Language,
) {
    let key = if edit.is_new {
        keys::ssh::SSH_NEW_TITLE
    } else {
        keys::ssh::SSH_EDIT_TITLE
    };
    let title = format(lang, key, &[("name", &edit.name)]);
    controls::label(
        canvas,
        &mut fonts.body,
        &title,
        content.x,
        content.y + (10.0 * scale) as i32,
        palette.fg,
        content.width,
    );
    let btn_h = (28.0 * scale).round().max(24.0) as u32;
    let field_top = content.y + (24.0 * scale) as i32;
    let field_bottom = content.bottom() - btn_h as i32 - (8.0 * scale) as i32;
    let row_h = (24.0 * scale).round().max(20.0) as u32;
    let max_rows = ((field_bottom - field_top).max(0) as u32 / row_h).max(1) as usize;
    let offset = if edit.focus >= max_rows {
        edit.focus + 1 - max_rows
    } else {
        0
    };
    let label_w = (150.0 * scale).round().max(80.0) as u32;
    let mut y = field_top;
    for (index, (label, value)) in edit.fields.iter().enumerate().skip(offset).take(max_rows) {
        let center = y + (row_h / 2) as i32;
        controls::label(
            canvas,
            &mut fonts.small,
            label,
            content.x,
            center,
            palette.muted,
            label_w.saturating_sub(4),
        );
        let field = Rect::new(
            content.x + label_w as i32,
            y,
            content.width.saturating_sub(label_w),
            row_h,
        );
        controls::field(
            canvas,
            &mut fonts.small,
            field,
            value,
            edit.focus == index,
            "",
            palette,
        );
        hit.modal.push((field, ModalHit::SshField(index)));
        y += row_h as i32;
    }
    super::form_actions::paint(canvas, hit, content, btn_h, palette, fonts, scale, lang);
}
