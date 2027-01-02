// SPDX-License-Identifier: GPL-3.0-or-later

//! Files tree list with reveal-on-selection scrolling and hit rows.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::FilesView;
use crate::ui::palette::Palette;

use super::super::controls;
use super::tree_row;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &FilesView,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    if view.rows.is_empty() {
        controls::label(
            canvas,
            &mut fonts.small,
            &view.empty,
            rect.x + 8,
            rect.y + (20.0 * s) as i32,
            palette.muted,
            rect.width.saturating_sub(16),
        );
        return;
    }
    let row_h = (26.0 * s).round().max(22.0) as i32;
    let visible = (rect.height as i32 / row_h).max(1) as usize;
    let selected = view.selected.min(view.rows.len() - 1);
    let offset = if selected >= visible {
        selected + 1 - visible
    } else {
        0
    };
    hit.file_offset = offset;
    let mut y = rect.y;
    for row in view.rows.iter().skip(offset).take(visible) {
        tree_row::paint(canvas, hit, row, rect, y, row_h, palette, fonts, s);
        y += row_h;
    }
}
