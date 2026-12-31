// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar compact search field with vector search icon.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::controls;

/// Paints the sidebar search field and records its hit rectangle.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_search(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    area: Rect,
    pad: i32,
    scale: f32,
    fonts: &mut UiFonts,
) -> Rect {
    let field_h = (28.0 * scale).round().max(24.0) as u32;
    let search = Rect::new(
        area.x + pad,
        area.y + pad,
        area.width.saturating_sub(pad as u32 * 2),
        field_h,
    );
    controls::field(
        canvas,
        &mut fonts.small,
        search,
        &model.sidebar.model.query,
        model.sidebar.search_focused,
        text(model.lang, keys::common::SIDEBAR_SEARCH),
        palette,
    );
    let icon_rect = Rect::new(
        search.right() - (22.0 * scale) as i32,
        search.y,
        (18.0 * scale) as u32,
        field_h,
    );
    icons::search(canvas, icon_rect, palette.muted, scale);
    hit.search = Some(search);
    search
}
