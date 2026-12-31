// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel import/export/revert row, inline error and save/reset footer.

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
    rect: Rect,
    pad: i32,
    inner_w: u32,
    y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    lang: Language,
) -> i32 {
    let btn_h = (26.0 * scale).round().max(24.0) as u32;
    let gap = (6.0 * scale).round().max(3.0) as u32;
    let btn_w = inner_w.saturating_sub(gap * 2) / 3;
    let items = [
        (keys::common::COMMON_IMPORT, ModalHit::ThemeImport),
        (keys::common::COMMON_EXPORT, ModalHit::ThemeExport),
        (keys::common::COMMON_REVERT, ModalHit::ThemeRevert),
    ];
    for (index, (key, hit_kind)) in items.into_iter().enumerate() {
        let r = Rect::new(
            rect.x + pad + index as i32 * (btn_w as i32 + gap as i32),
            y,
            btn_w,
            btn_h,
        );
        controls::button(
            canvas,
            &mut fonts.small,
            r,
            text(lang, key),
            palette.control_bg(),
            palette.fg,
            5.0,
        );
        hit.modal.push((r, hit_kind));
    }
    y + btn_h as i32 + (6.0 * scale) as i32
}
