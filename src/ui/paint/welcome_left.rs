// SPDX-License-Identifier: GPL-3.0-or-later

//! Welcome left action/recents list and right shortcut cheatsheet.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::WelcomeView;
use crate::ui::palette::Palette;

use super::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_left(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &WelcomeView,
    rect: Rect,
    pad: i32,
    width: u32,
    mut y: i32,
    bottom: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    controls::label(
        canvas,
        &mut fonts.small,
        &view.actions_title,
        rect.x + pad,
        y,
        palette.accent,
        width,
    );
    y += (14.0 * s) as i32;
    let row_h = (26.0 * s).round().max(22.0) as i32;
    let visible = (((bottom - y) / row_h).max(1) as usize).min(view.rows.len());
    let selected = view.selected.min(view.rows.len().saturating_sub(1));
    let offset = if selected >= visible {
        selected + 1 - visible
    } else {
        0
    };
    hit.welcome_offset = offset;
    for row in view.rows.iter().skip(offset).take(visible) {
        super::welcome_row::paint(
            canvas, hit, row, rect, pad, width, y, row_h, palette, fonts, s,
        );
        y += row_h;
    }
    if view.rows.len() <= view.actions_count {
        controls::label(
            canvas,
            &mut fonts.small,
            &view.no_recents,
            rect.x + pad,
            y + (12.0 * s) as i32,
            palette.muted,
            width,
        );
    }
}
