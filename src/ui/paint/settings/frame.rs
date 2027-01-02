// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings panel overlay frame composition.

use window::ui::Canvas;

use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, SettingsView};
use crate::ui::palette::Palette;

use super::super::controls;
use super::{footer, header, layout, rows};

/// Paints the settings panel and records hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SettingsView,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let scale = model.scale;
    let layout = layout::compute(model, view.error.is_some());
    hit.settings_panel = Some(layout.rect);
    canvas.shadow(
        layout.rect.x as f32 + 2.0,
        layout.rect.y as f32 + 6.0,
        layout.rect.width as f32,
        layout.rect.height as f32,
        (14.0 * scale).max(4.0),
        (20.0 * scale).max(6.0),
        palette.shadow,
    );
    controls::panel(
        canvas,
        layout.rect,
        palette.popup_bg,
        palette.focus_ring,
        (10.0 * scale).max(4.0),
    );
    header::paint(canvas, hit, view, &layout, model, palette, fonts);
    controls::field(
        canvas,
        &mut fonts.body,
        layout.filter,
        &view.filter,
        view.search_focused,
        &view.filter_placeholder,
        palette,
    );
    hit.settings_search = Some(layout.filter);
    rows::paint(canvas, hit, view, layout.body, palette, fonts, scale);
    footer::paint(canvas, hit, view, &layout, palette, fonts, scale);
}
