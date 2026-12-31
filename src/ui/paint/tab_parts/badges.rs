// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab badges: attention icon, progress bar, pin icon and pane count.

use super::super::controls;
use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::icons;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;
use window::ui::Canvas;
/// Extra width reserved at the inline end for attention/pane badges.
pub(crate) fn reserved(item: &TabWidgetItem, s: f32) -> u32 {
    let mut w = 0.0;
    if item.attention {
        w += 16.0;
    }
    if item.pinned {
        w += 16.0;
    }
    if item.panes > 1 {
        w += 24.0;
    }
    (w * s).round() as u32
}
/// Paints badges to the left of the close button and progress along the bottom.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(
    canvas: &mut Canvas,
    item: &TabWidgetItem,
    inner: Rect,
    center: i32,
    content_right: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    let mut x = content_right;
    if item.panes > 1 {
        x -= (24.0 * scale) as i32;
        let icon = Rect::new(
            x,
            center - (7.0 * scale) as i32,
            (12.0 * scale) as u32,
            (14.0 * scale) as u32,
        );
        icons::split(canvas, icon, palette.muted, scale, false);
        controls::label_tabular(
            canvas,
            &mut fonts.small,
            &item.panes.to_string(),
            x + (12.0 * scale) as i32,
            center,
            palette.muted,
            (12.0 * scale) as u32,
        );
    }
    if item.pinned {
        x -= (16.0 * scale) as i32;
        let rect = Rect::new(
            x,
            center - (7.0 * scale) as i32,
            (14.0 * scale) as u32,
            (14.0 * scale) as u32,
        );
        icons::pin(canvas, rect, palette.accent, scale);
    }
    if item.attention {
        x -= (16.0 * scale) as i32;
        let rect = Rect::new(
            x,
            center - (7.0 * scale) as i32,
            (14.0 * scale) as u32,
            (14.0 * scale) as u32,
        );
        icons::attention(canvas, rect, palette.attention, scale);
    }
    if let Some(progress) = item.progress {
        let bar_w = inner.width.saturating_sub((16.0 * scale) as u32);
        let filled = (bar_w * u32::from(progress.min(100)) / 100) as i32;
        let y = inner.bottom() - (4.0 * scale).round().max(2.0) as i32;
        let h = (2.0 * scale).round().max(1.0) as i32;
        canvas.fill_rect(
            inner.x + (8.0 * scale) as i32,
            y,
            bar_w as i32,
            h,
            palette.border,
        );
        canvas.fill_rect(
            inner.x + (8.0 * scale) as i32,
            y,
            filled,
            h,
            palette.progress,
        );
    }
}
