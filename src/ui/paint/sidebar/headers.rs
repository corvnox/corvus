// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section headers with animated chevrons, counts and quick actions.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{Language, keys, text};
use crate::model::sidebar::SidebarSection;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::controls;
use super::header_actions;

fn section_key(section: SidebarSection) -> &'static str {
    match section {
        SidebarSection::Workspaces => keys::common::SIDEBAR_WORKSPACES,
        SidebarSection::Favorites => keys::common::SIDEBAR_FAVORITES,
        SidebarSection::Ssh => keys::common::SIDEBAR_SSH,
        SidebarSection::Profiles => keys::common::SIDEBAR_PROFILES,
        SidebarSection::Recent => keys::common::SIDEBAR_RECENT,
    }
}

fn section_label(section: SidebarSection, lang: Language) -> &'static str {
    text(lang, section_key(section))
}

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
    super::chevron::paint(
        canvas,
        rect,
        palette.muted,
        if expanded { 1.0 } else { 0.0 },
        scale,
    );
    let text_x = rect.x + (18.0 * scale).round().max(12.0) as i32;
    let y_center = rect.y + (rect.height / 2) as i32;
    let count = super::entries::section_count(section, model);
    let actions_w = if section == SidebarSection::Workspaces {
        let w = ((24.0 * scale).round().max(24.0) as u32 * 3) + (4.0 * scale) as u32;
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
        section_label(section, model.lang),
        text_x,
        y_center,
        palette.muted,
        max_w,
    );
    let count_text = count.to_string();
    let count_w = fonts.small.measure(&count_text);
    let count_x = rect.right() - actions_w as i32 - count_w as i32 - (8.0 * scale) as i32;
    controls::label_tabular(
        canvas,
        &mut fonts.small,
        &count_text,
        count_x,
        y_center,
        palette.muted,
        count_w + 4,
    );
    hit.section_headers.push((rect, section));
    expanded
}
