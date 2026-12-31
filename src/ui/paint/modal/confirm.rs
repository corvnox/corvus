// SPDX-License-Identifier: GPL-3.0-or-later

//! Generic confirmation modal painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, ConfirmView};
use crate::ui::palette::Palette;

use super::super::controls;

/// Paints the confirmation dialog with preview and cancel/confirm buttons.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ConfirmView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let slide = ((1.0 - model.motion.overlay) * 6.0 * s) as i32;
    let base = crate::ui::layout::centered_modal(
        model.width,
        model.height,
        (520.0 * s).round() as u32,
        (260.0 * s).round() as u32,
    );
    let rect = Rect::new(base.x, base.y + slide, base.width, base.height);
    controls::panel(
        canvas,
        rect,
        palette.modal_bg,
        palette.border,
        (12.0 * s).max(4.0),
    );
    let pad = (18.0 * s).round().max(8.0) as i32;
    let inner_w = rect.width.saturating_sub(pad as u32 * 2);
    controls::label(
        canvas,
        &mut fonts.title,
        &view.title,
        rect.x + pad,
        rect.y + pad + 8,
        palette.fg,
        inner_w,
    );
    let mut y = rect.y + pad + (34.0 * s) as i32;
    let max_lines = (((rect.bottom() - pad - (42.0 * s) as i32) - y).max(0) as f32
        / (18.0 * s).max(1.0)) as usize;
    for line in controls::wrap_lines(&mut fonts.body, &view.body, inner_w)
        .into_iter()
        .take(max_lines.clamp(1, 8))
    {
        controls::label(
            canvas,
            &mut fonts.body,
            &line,
            rect.x + pad,
            y,
            palette.muted,
            inner_w,
        );
        y += (18.0 * s) as i32;
    }
    if let Some(preview) = &view.preview {
        y += (4.0 * s) as i32;
        let field = Rect::new(
            rect.x + pad,
            y,
            inner_w,
            (44.0 * s).round().max(22.0) as u32,
        );
        controls::field(canvas, &mut fonts.small, field, preview, false, "", palette);
    }
    super::dialog_buttons::paint(canvas, hit, rect, pad, palette, fonts, model, view.danger);
}
