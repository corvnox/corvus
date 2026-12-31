// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar frame: background, search field and section rendering loop.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarSection;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::headers;
use super::rows::entry_row_height;
use super::search::paint_search;

/// Paints the sidebar panel and records hit regions.
pub(crate) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    regions: &Regions,
    fonts: &mut UiFonts,
) {
    let area = regions.sidebar;
    if area.is_empty() {
        return;
    }
    let s = model.scale;
    canvas.fill_rect(
        area.x,
        area.y,
        area.width as i32,
        area.height as i32,
        palette.sidebar_bg,
    );
    canvas.fill_rect(
        area.right() - 1,
        area.y,
        1,
        area.height as i32,
        palette.border,
    );
    let handle_w = (6.0 * s).round().max(4.0) as u32;
    let rx = area.right() - handle_w as i32 / 2;
    let resize = Rect::new(rx, area.y, handle_w, area.height);
    hit.sidebar_resize = Some(resize);
    let pad = (10.0 * s).round().max(4.0) as i32;
    let search = paint_search(canvas, hit, model, palette, area, pad, s, fonts);
    let mut y = search.bottom() + pad;
    let bottom = area.bottom() - pad;
    let row_h = entry_row_height(s);
    let header_h = (28.0 * s).round().max(22.0) as i32;
    for section in SidebarSection::ALL {
        if y + header_h > bottom {
            break;
        }
        let inner_w = area.width.saturating_sub(pad as u32 * 2);
        let header_rect = Rect::new(area.x + pad, y, inner_w, header_h as u32);
        headers::paint_header(canvas, hit, section, model, palette, header_rect, fonts);
        y += header_h;
        if !model.sidebar.model.is_expanded(section) {
            continue;
        }
        let entry_rect = Rect::new(area.x + pad, y, inner_w, 0);
        crate::ui::paint::sidebar::entries::paint_entries(
            canvas, hit, section, model, palette, entry_rect, bottom, &mut y, row_h, fonts,
        );
        y += (6.0 * s).round().max(2.0) as i32;
    }
}
