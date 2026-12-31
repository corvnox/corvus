// SPDX-License-Identifier: GPL-3.0-or-later

//! Secondary terminal tab strip inside the active workspace.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::palette::Palette;

use super::super::tab_parts;
use super::buttons::paint_new_tab;

/// Paints the terminal tab strip and new-tab button, recording hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    regions: &Regions,
    fonts: &mut UiFonts,
) {
    let bar = regions.terminal_tabs;
    if bar.is_empty() {
        return;
    }
    let s = model.scale;
    super::super::surface::fill(canvas, bar, palette.terminal_strip_bg, palette);
    canvas.fill_rect(bar.x, bar.bottom() - 1, bar.width as i32, 1, palette.border);
    let pad = (8.0 * s).round().max(4.0) as i32;
    let mut x = bar.x + pad;
    let limit = bar.right() - pad;
    let close_size = (14.0 * s).round().max(10.0) as u32;
    let mut last_right = x;
    for item in &model.tabs.tabs {
        let width = super::metrics::tab_width(&mut fonts.title, item, s);
        if x + width as i32 > limit {
            break;
        }
        let rect = Rect::new(
            x,
            bar.y + (2.0 * s).round() as i32,
            width,
            bar.height.saturating_sub((4.0 * s).round() as u32),
        );
        let hovered = model.hover.tab == Some(item.tab) && !item.active;
        let tab_hit = tab_parts::paint_tab(
            canvas,
            item,
            rect,
            palette,
            fonts,
            s,
            close_size,
            &model.theme,
            hovered,
        );
        hit.tabs.push(tab_hit);
        x += width as i32;
        last_right = x;
    }
    let new_size = (22.0 * s).round().max(14.0) as u32;
    if last_right + new_size as i32 <= limit {
        let new_rect = Rect::new(
            last_right + pad / 2,
            bar.y + (bar.height - new_size) as i32 / 2,
            new_size,
            new_size,
        );
        let hovered = model.hover.button == Some(ChromeButton::NewTab);
        paint_new_tab(canvas, palette, new_rect, s, hovered);
        hit.new_tab = Some(new_rect);
    }
}
