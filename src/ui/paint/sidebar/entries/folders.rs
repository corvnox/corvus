// SPDX-License-Identifier: GPL-3.0-or-later

//! Favorite and recent folder entry rows.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::model::sidebar::{SidebarItem, matches_query};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::common::{path_label, row_at};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_folders(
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
    favorites: bool,
) -> usize {
    let query = model.sidebar.model.query.clone();
    let paths = if favorites {
        &model.sidebar.model.favorites
    } else {
        &model.sidebar.model.recent
    };
    let mut shown = 0usize;
    for (index, path) in paths.iter().enumerate() {
        let label = path_label(path);
        let detail = path.display().to_string();
        if !matches_query(&format!("{label} {detail}"), &query) {
            continue;
        }
        let item = if favorites {
            SidebarItem::Favorite(index)
        } else {
            SidebarItem::Recent(index)
        };
        if !row_at(
            canvas, hit, model, palette, fonts, rect, top, bottom, y, row_h, &label, &detail, item,
            None, false,
        ) {
            break;
        }
        shown += 1;
    }
    shown
}
