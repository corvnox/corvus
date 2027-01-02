// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette result rows mirroring window's centered selection window.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, PaletteView};
use crate::ui::palette::Palette;

use super::palette_layout::PaletteLayout;
use super::palette_row::paint_row;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &PaletteView,
    layer: &PaletteLayout,
    palette: &Palette,
    fonts: &mut UiFonts,
    model: &ChromeModel,
    s: f32,
) {
    let qpad = (12.0 * s).round().max(6.0) as i32;
    if view.items.is_empty() {
        controls_no_results(canvas, view, layer, palette, fonts);
        return;
    }
    let max_rows =
        ((layer.panel.height as i32 - layer.pad * 2 - layer.search.height as i32 - layer.pad)
            / layer.row_h.max(1))
        .max(1) as usize;
    let total = view.items.len();
    let visible = total.min(max_rows);
    let selected = view.selected.min(total - 1);
    let start = if total <= visible {
        0
    } else {
        selected.saturating_sub(visible / 2).min(total - visible)
    };
    hit.palette_offset = start;
    for slot in 0..visible {
        let index = start + slot;
        let Some(item) = view.items.get(index) else {
            break;
        };
        let row_y = layer.rows_y + layer.row_h * slot as i32;
        let row = Rect::new(
            layer.inner_x - 2,
            row_y + 2,
            layer.inner_w + 4,
            (layer.row_h - 4).max(1) as u32,
        );
        paint_row(canvas, item, row, index == selected, palette, fonts, s);
        hit.palette_rows.push(Rect::new(
            layer.inner_x,
            row_y,
            layer.inner_w,
            layer.row_h as u32,
        ));
    }
    let _ = (qpad, model);
}

fn controls_no_results(
    canvas: &mut Canvas,
    view: &PaletteView,
    layer: &PaletteLayout,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let label = if view.no_results.is_empty() {
        &view.placeholder
    } else {
        &view.no_results
    };
    super::controls::label(
        canvas,
        &mut fonts.body,
        label,
        layer.inner_x + 12,
        layer.rows_y + layer.row_h / 2,
        palette.muted,
        layer.inner_w.saturating_sub(12),
    );
}
