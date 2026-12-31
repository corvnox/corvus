// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace slot width computation.

use crate::ui::model::WorkspaceTabItem;

pub(crate) fn close_size(scale: f32) -> u32 {
    (24.0 * scale).round().max(24.0) as u32
}

pub(crate) fn slot_width(font: &mut window::ui::UiFont, item: &WorkspaceTabItem, s: f32) -> u32 {
    let title = font.measure(&item.title);
    let close = close_size(s);
    let icon = (14.0 * s).round().max(10.0) as u32;
    let pad = (16.0 * s) as u32;
    let min = (104.0 * s) as u32;
    let max = (224.0 * s) as u32;
    title.saturating_add(close + icon + pad * 2).clamp(min, max)
}
