// SPDX-License-Identifier: GPL-3.0-or-later
//! Generic sidebar row painting: surface, icon, title, detail and dot.
use super::super::controls::{self, TextWeight};
pub(super) use super::hint::paint_hint;
use super::row_icon;
use super::row_surface;
use crate::config::Density;
use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::palette::Palette;
use window::ui::{Canvas, Color};
/// Visual state flags for a generic sidebar row.
#[derive(Clone, Copy, Default)]
pub(super) struct RowVisual {
    pub active: bool,
    pub hovered: bool,
    pub pressed: bool,
}
/// Row height for one sidebar entry at `scale` and density.
pub(super) fn entry_row_height(scale: f32, density: Density) -> u32 {
    let logical = match density {
        Density::Comfortable => 31.0,
        Density::Compact => 26.0,
    };
    (logical * scale).round().max(24.0) as u32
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
    state: RowVisual,
    scale: f32,
) {
    row_surface::paint(canvas, palette, rect, state);
    let pad = (8.0 * scale).round().max(4.0) as i32;
    let icon_size = (16.0 * scale).round().max(12.0) as u32;
    row_icon::paint_icon(
        canvas,
        &item,
        Rect::new(rect.x + pad, rect.y, icon_size, rect.height),
        palette,
        scale,
    );
    if let Some(color) = dot {
        canvas.circle(
            (rect.x + pad + (icon_size / 2) as i32) as f32,
            (rect.y + rect.height as i32 / 2) as f32,
            3.0 * scale,
            color,
        );
    }
    let text_x = rect.x + pad + (20.0 * scale) as i32;
    let max_w = rect
        .width
        .saturating_sub((text_x - rect.x) as u32 + pad as u32);
    let center = rect.y + (rect.height / 2) as i32;
    let title_y = center - (6.0 * scale) as i32;
    let detail_y = center + (7.0 * scale) as i32;
    let weight = if state.active {
        TextWeight::Strong
    } else {
        TextWeight::Medium
    };
    let color = if state.active {
        palette.tab_active_fg
    } else {
        palette.fg
    };
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        label,
        text_x,
        title_y,
        color,
        max_w,
        weight,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        detail,
        text_x,
        detail_y,
        palette.muted,
        max_w,
    );
    hit.sidebar_items.push((rect, item));
}
