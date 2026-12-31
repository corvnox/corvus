// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab width calculation from title metrics and scale.

use crate::ui::model::TabWidgetItem;

pub(super) fn tab_width(font: &mut window::ui::UiFont, item: &TabWidgetItem, s: f32) -> u32 {
    let title = font.measure(&item.title);
    let extra = (10.0 * s) as u32 + 4;
    let close = (16.0 * s).round().max(10.0) as u32;
    let pad = (14.0 * s) as u32;
    let min = (78.0 * s) as u32;
    let max = (196.0 * s) as u32;
    title
        .saturating_add(extra + close + pad * 2)
        .clamp(min, max)
}
