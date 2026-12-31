// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared sidebar entry row placement, filtering and hint rows.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::rows::{RowVisual, paint_hint, paint_row};

#[allow(clippy::too_many_arguments)]
pub(super) fn row_at(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
    rect: Rect,
    top: i32,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    label: &str,
    detail: &str,
    item: SidebarItem,
    dot: Option<Color>,
    active: bool,
) -> bool {
    if *y + row_h as i32 <= top {
        *y += row_h as i32;
        return true;
    }
    if *y + row_h as i32 > bottom {
        return false;
    }
    let r = Rect::new(rect.x, *y, rect.width, row_h);
    let visual = RowVisual {
        active,
        hovered: model.sidebar.hover.as_ref() == Some(&item),
        pressed: model.sidebar.pressed.as_ref() == Some(&item),
    };
    paint_row(
        canvas,
        hit,
        palette,
        fonts,
        r,
        label,
        detail,
        item,
        dot,
        visual,
        model.scale,
    );
    *y += row_h as i32;
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn hint_row(
    canvas: &mut Canvas,
    palette: &Palette,
    fonts: &mut UiFonts,
    rect: Rect,
    top: i32,
    bottom: i32,
    y: &mut i32,
    row_h: u32,
    text: &str,
    icon: bool,
) {
    if *y + row_h as i32 <= top {
        *y += row_h as i32;
        return;
    }
    if *y + row_h as i32 > bottom {
        return;
    }
    let r = Rect::new(rect.x, *y, rect.width, row_h);
    paint_hint(canvas, palette, fonts, r, text, icon);
    *y += row_h as i32;
}

pub(super) fn path_label(path: &std::path::Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| path.display().to_string())
}
