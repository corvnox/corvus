// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section headers with collapse chevrons, counts and quick actions.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarSection;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::controls;
use super::header_actions;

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
    let count = super::entries::section_count(section, model);
    let actions_w = if section == SidebarSection::Workspaces {
        let w = ((24.0 * scale).round().max(16.0) as u32 * 3) + (4.0 * scale) as u32;
        header_actions::paint(canvas, hit, model, palette, rect, scale);
        w + 4
    } else {
        34
    };
    let max_w = rect
        .width
        .saturating_sub((text_x - rect.x) as u32 + actions_w);
    controls::label(
        canvas,
        &mut fonts.small,
        section.title(),
        text_x,
        y_center,
        palette.muted,
        max_w,
    );
    if section != SidebarSection::Workspaces {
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
    } else {
        let count_x =
            rect.right() - actions_w as i32 - (fonts.small.measure(&count.to_string()) as i32 + 6);
        controls::label(
            canvas,
            &mut fonts.small,
            &count.to_string(),
            count_x,
            y_center,
            palette.muted,
            30,
        );
    }
    hit.section_headers.push((rect, section));
    expanded
}
