// SPDX-License-Identifier: GPL-3.0-or-later

//! Divider strip painting with theme width, radius and hover/drag colors.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::split::Axis;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

pub(super) fn paint_one(
    canvas: &mut Canvas,
    model: &ChromeModel,
    palette: &Palette,
    divider: &crate::model::split::Divider,
) {
    let s = model.scale;
    let width = (model.theme.divider_visual_width as f32 * s)
        .round()
        .max(1.0) as i32;
    let radius = (model.theme.divider_radius as f32 * s).max(0.0);
    let color = if model.hover.drag_divider == Some(divider.split) {
        palette.divider_active
    } else if model.hover.divider == Some(divider.split) {
        palette.divider_hover
    } else {
        palette.divider
    };
    let strip = divider_strip(divider.rect, divider.axis, width);
    if radius > 0.5 {
        canvas.rounded_rect(
            strip.x as f32,
            strip.y as f32,
            strip.width as f32,
            strip.height as f32,
            radius,
            color,
        );
    } else {
        canvas.fill_rect(
            strip.x,
            strip.y,
            strip.width as i32,
            strip.height as i32,
            color,
        );
    }
}

fn divider_strip(rect: Rect, axis: Axis, width: i32) -> Rect {
    match axis {
        Axis::Columns => {
            let w = width.min(rect.width as i32).max(1) as u32;
            let x = rect.x + (rect.width as i32 - w as i32).max(0) / 2;
            Rect::new(x, rect.y, w, rect.height)
        }
        Axis::Rows => {
            let h = width.min(rect.height as i32).max(1) as u32;
            let y = rect.y + (rect.height as i32 - h as i32).max(0) / 2;
            Rect::new(rect.x, y, rect.width, h)
        }
    }
}
