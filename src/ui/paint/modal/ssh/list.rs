// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH manager profile list frame, empty state and action row.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{Language, keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::SshView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

use super::list_actions;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SshView,
    content: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    lang: Language,
) {
    let btn_h = (28.0 * scale).round().max(24.0) as u32;
    let list_bottom = content.bottom() - btn_h as i32 - (10.0 * scale) as i32;
    let row_h = (34.0 * scale).round().max(24.0) as u32;
    let max_rows = ((list_bottom - content.y).max(0) as u32 / row_h).max(1) as usize;
    if view.profiles.is_empty() {
        controls::label(
            canvas,
            &mut fonts.body,
            text(lang, keys::ssh::SSH_EMPTY),
            content.x + 8,
            content.y + (22.0 * scale) as i32,
            palette.muted,
            content.width.saturating_sub(16),
        );
    } else {
        super::list_rows::paint_rows(
            canvas,
            hit,
            view,
            content,
            list_bottom,
            row_h,
            max_rows,
            palette,
            fonts,
            scale,
        );
    }
    let btn_y = content.bottom() - btn_h as i32;
    let gap = (6.0 * scale) as i32;
    let btn_w = ((content.width as i32 - gap * 5) / 6).max(52) as u32;
    list_actions::paint(
        canvas, hit, content.x, btn_y, btn_w, btn_h, gap, palette, fonts, lang,
    );
}
