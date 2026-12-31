// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel box, header, preset buttons and save/reset actions.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::layout::centered_modal;
use crate::ui::model::{ChromeModel, ThemeView};
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

/// Paints the theme panel with presets, token fields and save/reset buttons.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    let rect = centered_modal(
        model.width,
        model.height,
        (620.0 * s).round() as u32,
        (700.0 * s).round() as u32,
    );
    controls::panel(
        canvas,
        rect,
        palette.modal_bg,
        palette.border,
        (12.0 * s).max(4.0),
    );
    let pad = (16.0 * s).round().max(8.0) as i32;
    let inner_w = rect.width.saturating_sub(pad as u32 * 2);
    controls::label(
        canvas,
        &mut fonts.title,
        "Tema de Corvus",
        rect.x + pad,
        rect.y + pad + 8,
        palette.fg,
        inner_w,
    );
    let close = Rect::new(
        rect.right() - pad - (24.0 * s) as i32,
        rect.y + pad,
        (24.0 * s).round().max(16.0) as u32,
        (24.0 * s).round().max(16.0) as u32,
    );
    controls::button(
        canvas,
        &mut fonts.small,
        close,
        "x",
        palette.control_bg(),
        palette.fg,
        5.0,
    );
    hit.modal.push((close, ModalHit::Close));
    let y = super::presets::paint(canvas, hit, view, rect, pad, inner_w, palette, fonts, s);
    super::tokens::paint(
        canvas, hit, view, model, rect, pad, inner_w, y, palette, fonts,
    );
    super::actions::paint(canvas, hit, view, rect, pad, inner_w, palette, fonts, s);
}
