// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab attention, pin and progress badge painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;

pub(super) fn paint(
    canvas: &mut Canvas,
    item: &TabWidgetItem,
    inner: Rect,
    center: i32,
    close_rect: Rect,
    palette: &Palette,
    scale: f32,
) {
    if item.attention {
        let cx = (close_rect.x - (7.0 * scale) as i32) as f32;
        canvas.circle(cx, center as f32, (3.0 * scale).max(2.0), palette.attention);
    } else if item.pinned {
        let cx = (close_rect.x - (7.0 * scale) as i32) as f32;
        canvas.circle(cx, center as f32, (2.2 * scale).max(1.5), palette.indicator);
    }
    if let Some(progress) = item.progress {
        let bar_w = inner.width.saturating_sub(8);
        let filled = (bar_w * u32::from(progress.min(100)) / 100) as i32;
        let y = inner.bottom() - 4;
        canvas.fill_rect(inner.x + 4, y, bar_w as i32, 2, palette.border);
        canvas.fill_rect(inner.x + 4, y, filled, 2, palette.progress);
    }
}
