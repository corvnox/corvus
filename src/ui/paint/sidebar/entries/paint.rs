// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar section dispatch and empty-state hint.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::SidebarSection;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::common::hint_row;
use super::folders::paint_folders;
use super::profiles::paint_profiles;
use super::ssh::paint_ssh;
use super::workspaces::paint_workspaces;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_entries(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    section: SidebarSection,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    fonts: &mut UiFonts,
) {
    let (shown, skipped) = match section {
        SidebarSection::Workspaces => (
            paint_workspaces(canvas, hit, model, palette, rect, bottom, y, row_h, fonts),
            false,
        ),
        SidebarSection::Favorites => (
            paint_folders(
                canvas, hit, model, palette, rect, bottom, y, row_h, fonts, true,
            ),
            false,
        ),
        SidebarSection::Recent => (
            paint_folders(
                canvas, hit, model, palette, rect, bottom, y, row_h, fonts, false,
            ),
            false,
        ),
        SidebarSection::Ssh => {
            paint_ssh(canvas, hit, model, palette, rect, bottom, y, row_h, fonts)
        }
        SidebarSection::Profiles => (
            paint_profiles(canvas, hit, model, palette, rect, bottom, y, row_h, fonts),
            false,
        ),
    };
    if shown == 0 && !skipped {
        hint_row(
            canvas,
            palette,
            fonts,
            rect,
            bottom,
            y,
            row_h,
            "Sin elementos",
        );
    }
}
