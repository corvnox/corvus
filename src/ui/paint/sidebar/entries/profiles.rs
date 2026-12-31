// SPDX-License-Identifier: GPL-3.0-or-later

//! Local shell profile entries.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::{SidebarItem, matches_query};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::common::row_at;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_profiles(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    top: i32,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    fonts: &mut UiFonts,
) -> usize {
    let query = model.sidebar.model.query.clone();
    let mut shown = 0usize;
    for (index, profile) in model.sidebar.profiles.iter().enumerate() {
        let label = profile.name.clone();
        let detail = profile.program.clone();
        if !matches_query(&format!("{label} {detail}"), &query) {
            continue;
        }
        if !row_at(
            canvas,
            hit,
            model,
            palette,
            fonts,
            rect,
            top,
            bottom,
            y,
            row_h,
            &label,
            &detail,
            SidebarItem::Profile(index),
            None,
            false,
        ) {
            break;
        }
        shown += 1;
    }
    shown
}
