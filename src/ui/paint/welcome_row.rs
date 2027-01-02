// SPDX-License-Identifier: GPL-3.0-or-later

//! One welcome quick-action/recent row with selection and detail text.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::WelcomeRowView;
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    row: &WelcomeRowView,
    rect: Rect,
    pad: i32,
    width: u32,
    y: i32,
    row_h: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let line = Rect::new(rect.x + pad, y, width, row_h as u32);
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
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &row.label,
        line.x + 10,
        y + row_h / 2,
        if row.selected {
            palette.tab_active_fg
        } else {
            palette.fg
        },
        width.saturating_sub(120),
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
        line.right() - 110,
        y + row_h / 2,
        palette.muted,
        100,
    );
    hit.welcome_rows.push(line);
}
