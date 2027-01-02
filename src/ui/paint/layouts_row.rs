// SPDX-License-Identifier: GPL-3.0-or-later

//! One layout manager row: name, default marker and preview detail.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::{ChromeModel, LayoutsRowView};
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    row: &LayoutsRowView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    y: i32,
    row_h: i32,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let line = Rect::new(rect.x + pad, y, inner_w, row_h as u32);
    if row.selected {
        controls::panel(
            canvas,
            line,
            palette.sidebar_row_selected,
            window::ui::Color::TRANSPARENT,
            (5.0 * s).max(3.0),
        );
        canvas.fill_rect(
            line.x,
            line.y + 3,
            2,
            line.height.saturating_sub(6) as i32,
            palette.accent,
        );
    }
    let title = if row.default {
        format!(
            "{} · {}",
            row.title,
            crate::i18n::text(model.lang, crate::i18n::keys::manager::LAYOUTS_DEFAULT_MARK)
        )
    } else {
        row.title.clone()
    };
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &title,
        line.x + 10,
        y + (11.0 * s) as i32,
        if row.selected {
            palette.tab_active_fg
        } else {
            palette.fg
        },
        inner_w.saturating_sub(20),
        if row.selected {
            TextWeight::Strong
        } else {
            TextWeight::Regular
        },
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &row.detail,
        line.x + 10,
        y + (25.0 * s) as i32,
        palette.muted,
        inner_w.saturating_sub(20),
    );
    hit.layouts_rows.push(line);
}
