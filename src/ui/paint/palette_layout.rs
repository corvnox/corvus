// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette layout metrics mirroring window's workspace palette.

use crate::geometry::Rect;
use crate::ui::model::{ChromeModel, PaletteView};

pub(super) struct PaletteLayout {
    pub panel: Rect,
    pub inner_x: i32,
    pub inner_w: u32,
    pub search: Rect,
    pub rows_y: i32,
    pub row_h: i32,
    pub pad: i32,
}

pub(super) fn layout(model: &ChromeModel, view: &PaletteView) -> PaletteLayout {
    let s = model.scale;
    let margin = (28.0 * s).round().max(16.0) as u32;
    let width = ((620.0 * s).round() as u32)
        .min(model.width.saturating_sub(margin * 2))
        .max(220);
    let pad = (12.0 * s).round().max(8.0) as u32;
    let row_h = (32.0 * s).round().max(24.0) as u32;
    let search_h = (38.0 * s).round().max(30.0) as u32;
    let visible_rows = view.items.len().clamp(1, 10);
    let panel_h = pad
        .saturating_add(search_h)
        .saturating_add(pad)
        .saturating_add(row_h.saturating_mul(visible_rows as u32))
        .saturating_add(pad)
        .min(model.height.saturating_sub(margin * 2).max(120));
    let panel_x = (model.width.saturating_sub(width)) / 2;
    let panel_y = (margin as f32 + (model.height as f32 * 0.14))
        .min((model.height.saturating_sub(panel_h + margin)) as f32)
        .max(margin as f32) as u32;
    let panel = Rect::new(panel_x as i32, panel_y as i32, width, panel_h);
    let inner_x = panel.x + pad as i32;
    let inner_w = panel.width.saturating_sub(pad * 2);
    let search = Rect::new(inner_x, panel.y + pad as i32, inner_w, search_h);
    let rows_y = search.bottom() + pad as i32;
    PaletteLayout {
        panel,
        inner_x,
        inner_w,
        search,
        rows_y,
        row_h: row_h as i32,
        pad: pad as i32,
    }
}
