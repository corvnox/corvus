// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section headers with collapse chevrons and counts.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarSection;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::controls;

/// Paints one section header and records its hit rectangle.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_header(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    section: SidebarSection,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    fonts: &mut UiFonts,
) -> bool {
    let scale = model.scale;
    let expanded = model.sidebar.model.is_expanded(section);
    super::chevron::paint(canvas, rect, palette.muted, expanded, scale);
    let text_x = rect.x + (18.0 * scale).round().max(12.0) as i32;
    let y_center = rect.y + (rect.height / 2) as i32;
    let max_w = rect.width.saturating_sub((24.0 * scale) as u32);
    controls::label(
        canvas,
        &mut fonts.small,
        section.title(),
        text_x,
        y_center,
        palette.muted,
        max_w,
    );
    let count = super::entries::section_count(section, model);
    let badge_x = rect.right() - (10.0 * scale).round().max(6.0) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        &count.to_string(),
        badge_x - 14,
        y_center,
        palette.muted,
        40,
    );
    hit.section_headers.push((rect, section));
    expanded
}
