// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings header: title, tab buttons and close control.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeModel, SettingsView};
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};
use super::layout::Layout;
use super::tabs::paint_tabs;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SettingsView,
    layout: &Layout,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
) {
    let scale = model.scale;
    let rect = layout.rect;
    let center = rect.y + layout.pad + layout.header_h as i32 / 2;
    controls::label_weighted(
        canvas,
        &mut fonts.title,
        &view.title,
        rect.x + layout.pad,
        center,
        palette.tab_active_fg,
        (140.0 * scale) as u32,
        TextWeight::Strong,
    );
    let title_w = fonts.title.measure(&view.title).min((160.0 * scale) as u32) as i32;
    let tab_x = rect.x + layout.pad + title_w + (16.0 * scale) as i32;
    paint_tabs(
        canvas, hit, view, tab_x, center, layout, palette, fonts, scale,
    );
    let close = Rect::new(rect.right() - layout.pad - 24, center - 12, 24, 24);
    icons::close(canvas, close, palette.muted, scale);
    hit.settings_close = Some(close);
}
