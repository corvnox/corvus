// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual tooltip panel anchored and clamped to the window.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::controls;

/// Paints the hovered control tooltip and records its rectangle.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let Some(tip) = &model.tooltip else {
        return;
    };
    let scale = model.scale;
    let max_w = ((260.0 * scale).round() as u32).max(80);
    let fitted = controls::fit_text(&mut fonts.small, &tip.text, max_w);
    let pad = (8.0 * scale).round().max(4.0) as u32;
    let width = (fonts.small.measure(&fitted) + pad * 2).min(max_w + pad * 2);
    let height = (22.0 * scale).round().max(20.0) as u32;
    let max_x = (model.width as i32 - width as i32 - 4).max(4);
    let x = tip.anchor.x.clamp(4, max_x);
    let gap = (6.0 * scale).round().max(3.0) as i32;
    let below = tip.anchor.y + tip.anchor.height as i32 + gap;
    let y = if below + height as i32 <= model.height as i32 - 4 {
        below
    } else {
        (tip.anchor.y - height as i32 - gap).max(4)
    };
    let rect = Rect::new(x, y, width, height);
    canvas.shadow(
        x as f32 + 1.0,
        y as f32 + 3.0,
        width as f32,
        height as f32,
        (6.0 * scale).max(3.0),
        (10.0 * scale).max(4.0),
        palette.shadow,
    );
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.border,
        (4.0 * scale).max(2.0),
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &fitted,
        rect.x + pad as i32,
        rect.y + height as i32 / 2,
        palette.fg,
        width.saturating_sub(pad * 2),
    );
    hit.tooltip = Some(rect);
}
