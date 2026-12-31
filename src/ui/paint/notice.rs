// SPDX-License-Identifier: GPL-3.0-or-later

//! Stacked toast notices with icon, state color and short fade.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::icons;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::controls;

/// Paints up to three stacked notices at the bottom-right corner.
pub(crate) fn paint(
    canvas: &mut Canvas,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    if model.notices.is_empty() {
        return;
    }
    let s = model.scale;
    let max_w = (420.0 * s).round() as u32;
    let height = (28.0 * s).round().max(24.0) as u32;
    let gap = (4.0 * s).round().max(2.0) as i32;
    let alpha = (255.0 * model.motion.notice.clamp(0.0, 1.0)) as u8;
    let mut y = model.height as i32 - height as i32 - (30.0 * s) as i32;
    for (index, notice) in model.notices.iter().rev().take(3).enumerate() {
        let width = fonts.small.measure(notice).saturating_add(44).min(max_w);
        let x = (model.width as i32).saturating_sub(width as i32 + 14)
            - index as i32 * (4.0 * s) as i32;
        let rect = Rect::new(x, y, width, height);
        let fill = palette.control_bg().with_alpha(alpha);
        let border = palette.border.with_alpha(alpha);
        controls::panel(canvas, rect, fill, border, 7.0);
        let icon_rect = Rect::new(
            rect.x + (7.0 * s) as i32,
            rect.y,
            (16.0 * s).round().max(12.0) as u32,
            height,
        );
        icons::info(canvas, icon_rect, palette.accent.with_alpha(alpha), s);
        controls::label(
            canvas,
            &mut fonts.small,
            notice,
            rect.x + (28.0 * s) as i32,
            rect.y + (height / 2) as i32,
            palette.fg.with_alpha(alpha),
            width.saturating_sub((36.0 * s) as u32),
        );
        y -= height as i32 + gap;
        if y < 0 {
            break;
        }
    }
}
