// SPDX-License-Identifier: GPL-3.0-or-later

//! One command palette result row: accent bar, title, description, shortcut.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::PaletteItem;
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};

/// Paints one palette row and returns its rectangle.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_row(
    canvas: &mut Canvas,
    item: &PaletteItem,
    row: Rect,
    selected: bool,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> Rect {
    if selected {
        controls::panel(
            canvas,
            row,
            palette.sidebar_row_selected,
            window::ui::Color::TRANSPARENT,
            (6.0 * scale).max(3.0),
        );
        let bar = (3.0 * scale).round().max(2.0) as i32;
        canvas.fill_rect(
            row.x,
            row.y + 3,
            bar,
            row.height.saturating_sub(6) as i32,
            palette.accent,
        );
    }
    let center = row.y + (row.height / 2) as i32;
    let shortcut_w = fonts.small.measure(&item.shortcut);
    let text_w = row
        .width
        .saturating_sub(shortcut_w + (28.0 * scale) as u32 + 12);
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &item.title,
        row.x + 12,
        center - (6.0 * scale) as i32,
        if selected {
            palette.tab_active_fg
        } else {
            palette.fg
        },
        text_w,
        if selected {
            TextWeight::Strong
        } else {
            TextWeight::Regular
        },
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &item.description,
        row.x + 12,
        center + (7.0 * scale) as i32,
        palette.muted,
        text_w,
    );
    controls::label(
        canvas,
        &mut fonts.small,
        &item.shortcut,
        row.right() - 10 - shortcut_w as i32,
        center,
        palette.muted,
        shortcut_w + 4,
    );
    row
}
