// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu popup painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::context::ContextMenuState;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::controls;

/// Paints the open context menu with clamped position and row hits.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    menu: &ContextMenuState,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    if menu.items.is_empty() {
        return;
    }
    let scale = model.scale;
    let mut max_w = (150.0 * scale) as u32;
    for item in &menu.items {
        max_w = max_w.max(fonts.body.measure(&item.label));
    }
    let width = max_w
        .saturating_add((34.0 * scale) as u32)
        .clamp((180.0 * scale) as u32, (360.0 * scale) as u32);
    let row_h = (27.0 * scale).round().max(18.0) as i32;
    let pad = (6.0 * scale).round().max(3.0) as i32;
    let height = row_h * menu.items.len() as i32 + pad * 2;
    let x = menu.x.min(model.width as i32 - width as i32 - 4).max(4);
    let y = menu.y.min(model.height as i32 - height - 4).max(4);
    let rect = Rect::new(x, y, width, height as u32);
    canvas.shadow(
        x as f32 + 2.0,
        y as f32 + 4.0,
        width as f32,
        height as f32,
        (10.0 * scale).max(4.0),
        (12.0 * scale).max(6.0),
        palette.shadow,
    );
    controls::panel(
        canvas,
        rect,
        palette.chrome_bg,
        palette.border,
        (8.0 * scale).max(4.0),
    );
    let mut row_y = y + pad;
    for item in &menu.items {
        let row = Rect::new(
            x + pad,
            row_y,
            width.saturating_sub(pad as u32 * 2),
            row_h as u32,
        );
        let color = if item.danger {
            palette.danger
        } else {
            palette.fg
        };
        let y_center = row.y + row_h / 2;
        controls::label(
            canvas,
            &mut fonts.body,
            &item.label,
            row.x + 10,
            y_center,
            color,
            row.width.saturating_sub(20),
        );
        hit.context_rows.push(row);
        row_y += row_h;
    }
}
