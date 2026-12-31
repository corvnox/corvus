// SPDX-License-Identifier: GPL-3.0-or-later
//! Sidebar frame: background, scroll offset, search, sections and scrollbar.
use super::frame_metrics::{content_height, paint_scrollbar};
use super::headers;
use super::rows::entry_row_height;
use super::search::paint_search;
use crate::geometry::Rect;
use crate::model::sidebar::SidebarSection;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;
use window::ui::Canvas;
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
    super::super::surface::fill(canvas, area, palette.sidebar_bg, palette);
    canvas.fill_rect(
        area.right() - 1,
        area.y,
        1,
        area.height as i32,
        palette.border,
    );
    let handle_w = (6.0 * s).round().max(4.0) as u32;
    let resize = Rect::new(
        area.right() - handle_w as i32 / 2,
        area.y,
        handle_w,
        area.height,
    );
    hit.sidebar_resize = Some(resize);
    let pad = (10.0 * s).round().max(4.0) as i32;
    let search = paint_search(canvas, hit, model, palette, area, pad, s, fonts);
    let top = search.bottom() + pad;
    let bottom = area.bottom() - pad;
    let row_h = entry_row_height(s, model.ui.density);
    let header_h = if matches!(model.ui.density, crate::config::Density::Compact) {
        (24.0 * s).round().max(20.0) as i32
    } else {
        (28.0 * s).round().max(22.0) as i32
    };
    let gap = if matches!(model.ui.density, crate::config::Density::Compact) {
        4
    } else {
        6
    };
    let content = content_height(model, row_h, header_h, (gap as f32 * s) as i32);
    let viewport = (bottom - top).max(1);
    let max_scroll = (content - viewport).max(0);
    let scroll = (model.sidebar.model.scroll.max(0) as f32 * s).round() as i32;
    let scroll = scroll.min(max_scroll);
    hit.sidebar_scroll_max = max_scroll;
    let mut y = top - scroll;
    let inner_w = area.width.saturating_sub(pad as u32 * 2);
    for section in SidebarSection::ALL {
        let header_rect = Rect::new(area.x + pad, y, inner_w, header_h as u32);
        if header_rect.bottom() > top && y < bottom {
            headers::paint_header(canvas, hit, section, model, palette, header_rect, fonts);
        }
        y += header_h;
        if !model.sidebar.model.is_expanded(section) {
            continue;
        }
        let entry_rect = Rect::new(area.x + pad, y, inner_w, 0);
        crate::ui::paint::sidebar::entries::paint_entries(
            canvas, hit, section, model, palette, entry_rect, top, bottom, &mut y, row_h, fonts,
        );
        y += (gap as f32 * s) as i32;
    }
    paint_scrollbar(
        canvas, palette, area, top, bottom, max_scroll, scroll, content,
    );
}
