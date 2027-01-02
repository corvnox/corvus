// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout manager overlay painting: list, previews, inline edit and hints.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, LayoutsView};
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};
use super::layouts_rows;

/// Paints the layout manager overlay and records hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &LayoutsView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let width = ((620.0 * s).round() as u32)
        .min(model.width.saturating_sub(32))
        .max(300);
    let height = ((450.0 * s).round() as u32)
        .min(model.height.saturating_sub(32))
        .max(220);
    let x = ((model.width.saturating_sub(width)) / 2) as i32;
    let y = ((model.height.saturating_sub(height)) / 2) as i32;
    let rect = Rect::new(x, y, width, height);
    hit.layouts_panel = Some(rect);
    canvas.shadow(
        x as f32 + 2.0,
        y as f32 + 6.0,
        width as f32,
        height as f32,
        (14.0 * s).max(4.0),
        (20.0 * s).max(6.0),
        palette.shadow,
    );
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.focus_ring,
        (10.0 * s).max(4.0),
    );
    let pad = (14.0 * s).round().max(7.0) as i32;
    let center = rect.y + pad + (10.0 * s) as i32;
    controls::label_weighted(
        canvas,
        &mut fonts.title,
        &view.title,
        rect.x + pad,
        center,
        palette.tab_active_fg,
        width.saturating_sub((pad as u32) * 2 + 32),
        TextWeight::Strong,
    );
    let close = Rect::new(rect.right() - pad - 24, center - 12, 24, 24);
    icons::close(canvas, close, palette.muted, s);
    hit.layouts_close = Some(close);
    let inner_w = width.saturating_sub((pad as u32) * 2);
    let hint_y = rect.bottom() - pad - (8.0 * s) as i32;
    let mut y = center + (20.0 * s) as i32;
    if let Some(buffer) = &view.editing {
        controls::label(
            canvas,
            &mut fonts.small,
            &view.edit_label,
            rect.x + pad,
            y + (8.0 * s) as i32,
            palette.muted,
            inner_w,
        );
        let field = Rect::new(
            rect.x + pad,
            y + (14.0 * s) as i32,
            inner_w,
            (28.0 * s).round().max(24.0) as u32,
        );
        controls::field(canvas, &mut fonts.body, field, buffer, true, "", palette);
        hit.layouts_edit = Some(field);
        y = field.bottom() + (8.0 * s) as i32;
    }
    let _ = layouts_rows::paint(
        canvas, hit, view, rect, pad, inner_w, y, hint_y, model, palette, fonts, s,
    );
    layouts_rows::paint_hint(canvas, view, rect.x + pad, hint_y, inner_w, palette, fonts);
}
