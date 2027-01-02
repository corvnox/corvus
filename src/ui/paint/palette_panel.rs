// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette modal: scrim, panel frame and window-style search field.

use window::ui::{Canvas, Color};

use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, PaletteView};
use crate::ui::palette::Palette;

use super::controls;
use super::palette_layout::layout;
use super::palette_rows;

pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &PaletteView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let s = model.scale;
    canvas.fill_rect(
        0,
        0,
        model.width as i32,
        model.height as i32,
        Color::rgba(0, 0, 0, if palette.light { 80 } else { 120 }),
    );
    let layout = layout(model, view);
    let r = layout.panel;
    canvas.shadow(
        r.x as f32,
        r.y as f32 + 8.0 * s,
        r.width as f32,
        r.height as f32,
        (14.0 * s).max(8.0),
        26.0 * s,
        palette.shadow.with_alpha(190),
    );
    controls::panel(
        canvas,
        r,
        palette.popup_bg,
        palette.border.with_alpha(170),
        (14.0 * s).max(8.0),
    );
    let recessed = if palette.light {
        palette.popup_bg.mix(Color::BLACK, 8)
    } else {
        palette.popup_bg.mix(Color::BLACK, 34)
    };
    controls::panel(
        canvas,
        layout.search,
        recessed,
        Color::TRANSPARENT,
        (8.0 * s).max(5.0),
    );
    let query_color = if view.query.is_empty() {
        palette.muted
    } else {
        palette.fg
    };
    let query_text = if view.query.is_empty() {
        &view.placeholder
    } else {
        &view.query
    };
    controls::label(
        canvas,
        &mut fonts.body,
        query_text,
        layout.search.x + (12.0 * s) as i32,
        layout.search.y + (layout.search.height / 2) as i32,
        query_color,
        layout.search.width.saturating_sub((24.0 * s) as u32),
    );
    palette_rows::paint(canvas, hit, view, &layout, palette, fonts, model, s);
}
