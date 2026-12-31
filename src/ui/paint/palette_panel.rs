// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette popup painting: panel frame, search field and rows.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, PaletteView};
use crate::ui::palette::Palette;

use super::controls;
use super::palette_rows;

/// Paints the palette search box and filtered command rows.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &PaletteView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let scale = model.scale;
    let width = ((560.0 * scale).round() as u32)
        .min(model.width.saturating_sub(40))
        .max(120);
    let x = ((model.width.saturating_sub(width)) / 2) as i32;
    let base_y = ((46.0 * scale).round() as i32).max(8);
    let slide = ((1.0 - model.motion.overlay) * 8.0 * scale) as i32;
    let y = base_y + slide;
    let field_h = (38.0 * scale).round().max(24.0) as u32;
    let row_h = (32.0 * scale).round().max(22.0) as u32;
    let visible = view.items.len().min(8);
    let empty_h = if view.items.is_empty() {
        (30.0 * scale) as u32
    } else {
        0
    };
    let total_h = field_h + row_h * visible as u32 + empty_h + (16.0 * scale) as u32;
    let rect = Rect::new(x, y, width, total_h);
    canvas.shadow(
        x as f32 + 2.0,
        y as f32 + 6.0,
        width as f32,
        total_h as f32,
        (12.0 * scale).max(4.0),
        (18.0 * scale).max(6.0),
        palette.shadow,
    );
    controls::panel(
        canvas,
        rect,
        palette.popup_bg,
        palette.border,
        (10.0 * scale).max(4.0),
    );
    let pad = (8.0 * scale).round().max(4.0) as i32;
    let field = Rect::new(
        rect.x + pad,
        rect.y + pad,
        width.saturating_sub(pad as u32 * 2),
        field_h,
    );
    controls::field(
        canvas,
        &mut fonts.body,
        field,
        &view.query,
        true,
        text(model.lang, keys::context::PALETTE_PLACEHOLDER),
        palette,
    );
    if view.items.is_empty() {
        controls::label(
            canvas,
            &mut fonts.small,
            text(model.lang, keys::context::PALETTE_NO_RESULTS),
            rect.x + pad + 8,
            field.bottom() + pad + (14.0 * scale) as i32,
            palette.muted,
            width.saturating_sub((pad as u32) * 2 + 16),
        );
        return;
    }
    palette_rows::paint(
        canvas,
        hit,
        view,
        rect,
        field.bottom() + pad / 2,
        row_h,
        pad,
        palette,
        fonts,
        scale,
    );
}
