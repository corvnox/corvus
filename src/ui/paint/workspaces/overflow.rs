// SPDX-License-Identifier: GPL-3.0-or-later

//! Horizontal overflow layout for the workspace bar (active always visible).

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::WorkspaceTabsView;

use super::metrics;

pub(super) struct BarLayout {
    pub slots: Vec<(Rect, usize)>,
    pub scroll: i32,
    pub max_scroll: i32,
}

pub(super) fn compute(
    fonts: &mut UiFonts,
    view: &WorkspaceTabsView,
    bar: Rect,
    start: i32,
    end: i32,
    requested: i32,
    scale: f32,
) -> BarLayout {
    let avail = (end - start).max(1);
    let widths: Vec<u32> = view
        .items
        .iter()
        .map(|item| metrics::slot_width(&mut fonts.title, item, scale))
        .collect();
    let total: i32 = widths.iter().map(|w| *w as i32).sum();
    let max_scroll = (total - avail).max(0);
    let mut scroll = requested.clamp(0, max_scroll);
    if requested <= 0
        && let Some(active_index) = view.items.iter().position(|item| item.active)
    {
        let before: i32 = widths.iter().take(active_index).map(|w| *w as i32).sum();
        let after = before + widths[active_index] as i32;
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
    BarLayout {
        slots,
        scroll,
        max_scroll,
    }
}
