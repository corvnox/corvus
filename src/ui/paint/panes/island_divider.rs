// SPDX-License-Identifier: GPL-3.0-or-later

//! Soft rounded pill divider handle between pane islands.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::split::{Axis, Divider};
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

pub(super) fn paint(
    canvas: &mut Canvas,
    model: &ChromeModel,
    palette: &Palette,
    divider: &Divider,
) {
    let s = model.scale;
    let dragging = model.hover.drag_divider == Some(divider.split);
    let hovered = model.hover.divider == Some(divider.split);
    let thickness = ((2.0 * s).round().max(1.0) as i32) + i32::from(hovered || dragging);
    let length = (32.0 * s).round().max(12.0) as i32;
    let color = if dragging {
        palette.accent
    } else if hovered {
        palette.divider_hover
    } else {
        palette.border.mix(palette.divider, 45)
    };
    let (rect, radius) = match divider.axis {
        Axis::Columns => {
            let x = divider.rect.x + (divider.rect.width as i32 - thickness) / 2;
            let len = length.min(divider.rect.height as i32 - 8).max(4);
            let y = divider.rect.y + (divider.rect.height as i32 - len) / 2;
            (
                Rect::new(x, y, thickness as u32, len as u32),
                thickness as f32 / 2.0,
            )
        }
        Axis::Rows => {
            let y = divider.rect.y + (divider.rect.height as i32 - thickness) / 2;
            let len = length.min(divider.rect.width as i32 - 8).max(4);
            let x = divider.rect.x + (divider.rect.width as i32 - len) / 2;
            (
                Rect::new(x, y, len as u32, thickness as u32),
                thickness as f32 / 2.0,
            )
        }
    };
    canvas.rounded_rect(
        rect.x as f32,
        rect.y as f32,
        rect.width as f32,
        rect.height as f32,
        radius,
        color,
    );
}
