// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal tab width computation from title metrics and scale.

use crate::ui::model::TabWidgetItem;

pub(crate) fn close_size(scale: f32) -> u32 {
    (24.0 * scale).round().max(24.0) as u32
}

pub(super) fn tab_width(font: &mut window::ui::UiFont, item: &TabWidgetItem, s: f32) -> u32 {
    let title = font.measure(&item.title);
    let icon = (16.0 * s).round().max(12.0) as u32;
    let close = close_size(s);
    let badges = ((14.0 + if item.panes > 1 { 14.0 } else { 0.0 }) * s).round() as u32;
    let pad = (14.0 * s) as u32;
    let min = (104.0 * s) as u32;
    let max = (220.0 * s) as u32;
    title
        .saturating_add(icon + badges + close + pad * 2)
        .clamp(min, max)
}
