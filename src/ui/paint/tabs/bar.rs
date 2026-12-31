// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab bar frame, width computation and slot loop.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::tab_parts;
use super::buttons::{paint_new_tab, paint_toggle};

/// Paints the tab bar and corner buttons, recording all hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    regions: &Regions,
    fonts: &mut UiFonts,
) {
    let bar = regions.tab_bar;
    if bar.is_empty() {
        return;
    }
    let s = model.scale;
    canvas.fill_rect(
        bar.x,
        bar.y,
        bar.width as i32,
        bar.height as i32,
        palette.chrome_bg,
    );
    canvas.fill_rect(bar.x, bar.bottom() - 1, bar.width as i32, 1, palette.border);
    let pad = (6.0 * s).round().max(3.0) as i32;
    let btn = bar.height.saturating_sub((10.0 * s) as u32);
    let toggle = Rect::new(bar.x + pad, bar.y + (bar.height - btn) as i32 / 2, btn, btn);
    paint_toggle(canvas, palette, toggle, s);
    hit.sidebar_toggle = Some(toggle);
    let manage = super::ssh_button::paint(canvas, hit, bar, pad, btn, palette, fonts);

    let mut x = toggle.right() + pad;
    let limit = manage.x - pad;
    let close_size = (16.0 * s).round().max(10.0) as u32;
    let mut last_right = x;
    for item in &model.tabs.tabs {
        let width = super::metrics::tab_width(&mut fonts.title, item, s);
        if x + width as i32 > limit {
            break;
        }
        let rect = Rect::new(
            x,
            bar.y + pad / 2,
            width,
            bar.height.saturating_sub(pad as u32),
        );
        let tab_hit = tab_parts::paint_tab(
            canvas,
            item,
            rect,
            palette,
            fonts,
            s,
            close_size,
            &model.theme,
        );
        hit.tabs.push(tab_hit);
        x += width as i32;
        last_right = x;
    }
    let new_size = (24.0 * s).round().max(16.0) as u32;
    if last_right + new_size as i32 <= limit {
        let new_rect = Rect::new(
            last_right + pad / 2,
            bar.y + (bar.height - new_size) as i32 / 2,
            new_size,
            new_size,
        );
        paint_new_tab(canvas, palette, new_rect, s);
        hit.new_tab = Some(new_rect);
    }
}
