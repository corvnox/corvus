// SPDX-License-Identifier: GPL-3.0-or-later

//! Secondary terminal tab strip with overflow scrolling and active visibility.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::layout::Regions;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::palette::Palette;

use super::super::tab_parts;
use super::buttons::paint_new_tab;
use super::{metrics, overflow};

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
    let hairline = palette.border.mix(palette.background, 45);
    canvas.fill_rect(bar.x, bar.bottom() - 1, bar.width as i32, 1, hairline);
    let pad = (8.0 * s).round().max(4.0) as i32;
    let new_size = (24.0 * s).round().max(24.0) as u32;
    let new_rect = Rect::new(
        bar.right() - pad - new_size as i32,
        bar.y + (bar.height - new_size) as i32 / 2,
        new_size,
        new_size,
    );
    let hovered = model.hover.button == Some(ChromeButton::NewTab);
    let pressed = model.hover.pressed_button == Some(ChromeButton::NewTab);
    paint_new_tab(canvas, palette, new_rect, s, hovered, pressed);
    hit.new_tab = Some(new_rect);
    let start = bar.x + pad;
    let end = new_rect.x - pad / 2;
    let layout = overflow::compute(fonts, &model.tabs, bar, start, end, model.tab_scroll, s);
    hit.tab_scroll = layout.scroll;
    hit.tab_scroll_max = layout.max_scroll;
    let close_size = metrics::close_size(s);
    let slot_y = bar.y + (2.0 * s).round() as i32;
    let slot_h = bar.height.saturating_sub((4.0 * s).round() as u32);
    for (rect, index) in layout.slots {
        let Some(item) = model.tabs.tabs.get(index) else {
            continue;
        };
        let slot_rect = Rect::new(rect.x, slot_y, rect.width, slot_h);
        let hovered = model.hover.tab == Some(item.tab) && !item.active;
        let pressed = model.hover.pressed_tab == Some(item.tab) && !item.active;
        let close_hovered = model.hover.tab_close == Some(item.tab);
        let tab_hit = tab_parts::paint_tab(
            canvas,
            item,
            slot_rect,
            palette,
            fonts,
            s,
            close_size,
            &model.theme,
            hovered,
            pressed,
            close_hovered,
            model.motion.hover,
        );
        hit.tabs.push(tab_hit);
    }
    if layout.scroll > 0 {
        super::super::fade::paint(
            canvas,
            Rect::new(start, bar.y, bar.width, bar.height),
            palette.terminal_strip_bg,
            true,
            s,
        );
    }
    if layout.scroll < layout.max_scroll {
        super::super::fade::paint(
            canvas,
            Rect::new(end - (10.0 * s) as i32, bar.y, bar.width, bar.height),
            palette.terminal_strip_bg,
            false,
            s,
        );
    }
}
