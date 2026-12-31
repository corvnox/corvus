// SPDX-License-Identifier: GPL-3.0-or-later

//! Horizontal overflow layout for the terminal tab strip.

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::TabWidgetSnapshot;

use super::metrics;

pub(super) struct StripLayout {
    pub slots: Vec<(Rect, usize)>,
    pub scroll: i32,
    pub max_scroll: i32,
}

pub(super) fn compute(
    fonts: &mut UiFonts,
    view: &TabWidgetSnapshot,
    bar: Rect,
    start: i32,
    end: i32,
    requested: i32,
    scale: f32,
) -> StripLayout {
    let avail = (end - start).max(1);
    let widths: Vec<u32> = view
        .tabs
        .iter()
        .map(|item| metrics::tab_width(&mut fonts.title, item, scale))
        .collect();
    let total: i32 = widths.iter().map(|w| *w as i32).sum();
    let max_scroll = (total - avail).max(0);
    let mut scroll = requested.clamp(0, max_scroll);
    if requested <= 0
        && let Some(active) = view.tabs.iter().position(|item| item.active)
    {
        let before: i32 = widths.iter().take(active).map(|w| *w as i32).sum();
        let after = before + widths[active] as i32;
        if after > scroll + avail {
            scroll = (after - avail).min(max_scroll);
        }
    }
    let mut slots = Vec::new();
    let mut x = start - scroll;
    for (index, width) in widths.iter().enumerate() {
        let rect = Rect::new(x, bar.y, *width, bar.height);
        if rect.right() > start && rect.x < end {
            slots.push((rect, index));
        }
        x += *width as i32;
    }
    StripLayout {
        slots,
        scroll,
        max_scroll,
    }
}
