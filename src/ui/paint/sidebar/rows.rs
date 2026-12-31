// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar row painting: title, detail and status badge dot.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::palette::Palette;

use super::super::controls;

/// Row height for one sidebar entry at `scale`.
pub(super) fn entry_row_height(scale: f32) -> u32 {
    (34.0 * scale).round().max(22.0) as u32
}

/// Paints one sidebar entry row and records its hit item.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_row(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    palette: &Palette,
    fonts: &mut UiFonts,
    rect: Rect,
    label: &str,
    detail: &str,
    item: SidebarItem,
    dot: Option<Color>,
    active: bool,
) {
    if active {
        controls::panel(
            canvas,
            rect,
            palette.row_selected(),
            palette.accent,
            (rect.height as f32 * 0.16).min(8.0),
        );
    }
    let pad = (8.0 * fonts.small.height() as f32 / 12.0).max(4.0) as i32;
    let max_w = rect
        .width
        .saturating_sub((pad as u32) * 2 + if dot.is_some() { 16 } else { 0 });
    let center = rect.y + (rect.height / 2) as i32;
    let title_y = center - (fonts.small.height() as i32 / 2).max(4);
    let detail_y = center + (fonts.small.height() as i32 / 2).max(4);
    controls::label(
        canvas,
        &mut fonts.body,
        label,
        rect.x + pad,
        title_y,
        palette.fg,
        max_w,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        detail,
        rect.x + pad,
        detail_y,
        palette.muted,
        max_w,
    );
    if let Some(color) = dot {
        let cx = (rect.right() - 10) as f32;
        let cy = center as f32;
        canvas.circle(cx, cy, 3.5, color);
    }
    hit.sidebar_items.push((rect, item));
}

/// Paints a muted informational row (empty state, unavailable helper).
pub(super) fn paint_hint(
    canvas: &mut Canvas,
    palette: &Palette,
    fonts: &mut UiFonts,
    rect: Rect,
    text: &str,
) {
    let y_center = rect.y + (rect.height / 2) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        text,
        rect.x + 8,
        y_center,
        palette.muted,
        rect.width.saturating_sub(16),
    );
}
