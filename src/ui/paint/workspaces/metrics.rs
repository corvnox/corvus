// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace slot width computation.

use crate::ui::model::WorkspaceTabItem;

pub(super) fn slot_width(font: &mut window::ui::UiFont, item: &WorkspaceTabItem, s: f32) -> u32 {
    let title = font.measure(&item.title);
    let close = (14.0 * s).round().max(10.0) as u32;
    let dot = (10.0 * s).round() as u32;
    let pad = (16.0 * s) as u32;
    let min = (88.0 * s) as u32;
    let max = (214.0 * s) as u32;
    title.saturating_add(close + dot + pad * 2).clamp(min, max)
}
