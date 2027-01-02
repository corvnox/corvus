// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager list with reveal-on-selection scrolling and hint label.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, LayoutsView};
use crate::ui::palette::Palette;

use super::controls;
use super::layouts_row;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &LayoutsView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    mut y: i32,
    hint_y: i32,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) -> i32 {
    if view.rows.is_empty() {
        controls::label(
            canvas,
            &mut fonts.body,
            &view.empty,
            rect.x + pad,
            y + (24.0 * s) as i32,
            palette.muted,
            inner_w,
        );
        return y;
    }
    let row_h = (36.0 * s).round().max(28.0) as i32;
    let visible = (((hint_y - y) / row_h).max(1) as usize).min(view.rows.len());
    let selected = view.selected.min(view.rows.len() - 1);
    let offset = if selected >= visible {
        selected + 1 - visible
    } else {
        0
    };
    hit.layouts_offset = offset;
    for row in view.rows.iter().skip(offset).take(visible) {
        layouts_row::paint(
            canvas, hit, row, rect, pad, inner_w, y, row_h, model, palette, fonts, s,
        );
        y += row_h;
    }
    y
}

pub(super) fn paint_hint(
    canvas: &mut Canvas,
    view: &LayoutsView,
    x: i32,
    hint_y: i32,
    inner_w: u32,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    controls::label(
        canvas,
        &mut fonts.small,
        &view.hint,
        x,
        hint_y,
        palette.muted,
        inner_w,
    );
}
