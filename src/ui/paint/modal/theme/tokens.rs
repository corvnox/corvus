// SPDX-License-Identifier: GPL-3.0-or-later

//! Collapsible grouped theme token rows with swatches and scrolling.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::icons;
use crate::ui::model::{ChromeModel, THEME_GROUPS, ThemeView};
use crate::ui::palette::Palette;

use super::token_row::paint_token;
use crate::ui::paint::controls;

/// Paints grouped token rows and editable hex fields.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    area: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    model: &ChromeModel,
) {
    let s = model.scale;
    let row_h = (24.0 * s).round().max(24.0) as u32;
    let header_h = (24.0 * s).round().max(24.0) as i32;
    let gap = (8.0 * s).round().max(4.0) as u32;
    let col_w = area.width.saturating_sub(gap) / 2;
    let label_w = (128.0 * s).round().max(72.0) as u32;
    let swatch = (10.0 * s).round().max(6.0) as u32;
    let scroll = (view.scroll.max(0) as f32 * s).round() as i32;
    let mut y = area.y - scroll;
    y = super::ansi::paint(canvas, hit, view, area, y, palette, fonts, model);
    for (group_index, (key, start, count)) in THEME_GROUPS.iter().enumerate() {
        if y + header_h > area.y && y < area.bottom() {
            let collapsed = view.collapsed.get(group_index).copied().unwrap_or(false);
            let header = Rect::new(area.x, y, area.width, header_h as u32);
            icons::chevron(
                canvas,
                header,
                palette.muted,
                if collapsed { 0.0 } else { 1.0 },
                s,
            );
            let name = view.groups.get(group_index).copied().unwrap_or(key);
            controls::label(
                canvas,
                &mut fonts.small,
                name,
                header.x + (16.0 * s) as i32,
                y + header_h / 2,
                palette.accent,
                area.width.saturating_sub((20.0 * s) as u32),
            );
            hit.modal.push((header, ModalHit::ThemeGroup(group_index)));
        }
        y += header_h;
        if view.collapsed.get(group_index).copied().unwrap_or(false) {
            continue;
        }
        let rows = (*count).div_ceil(2) as u32;
        for row in 0..rows {
            let row_top = y + row as i32 * row_h as i32;
            if row_top + row_h as i32 <= area.y || row_top >= area.bottom() {
                continue;
            }
            for col in 0..2usize {
                let idx = row as usize * 2 + col;
                if idx >= *count {
                    break;
                }
                let index = start + idx;
                let x = area.x + col as i32 * (col_w as i32 + gap as i32);
                paint_token(
                    canvas, hit, view, index, x, row_top, col_w, row_h, label_w, swatch, s,
                    palette, fonts,
                );
            }
        }
        y += rows as i32 * row_h as i32 + (4.0 * s) as i32;
    }
}
