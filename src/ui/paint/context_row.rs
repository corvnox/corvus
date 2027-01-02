// SPDX-License-Identifier: GPL-3.0-or-later

//! One context menu item row with hover highlight and accent edge.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::context::ContextMenuItem;
use crate::ui::fonts::UiFonts;
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    item: &ContextMenuItem,
    row: Rect,
    selected: bool,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> Rect {
    if selected && item.enabled {
        controls::panel(
            canvas,
            row,
            palette.sidebar_row_selected,
            Color::TRANSPARENT,
            (5.0 * scale).max(3.0),
        );
        canvas.fill_rect(
            row.x,
            row.y + 4,
            2,
            row.height.saturating_sub(8) as i32,
            palette.accent,
        );
    }
    let color = if !item.enabled {
        palette.disabled_fg
    } else if item.danger {
        palette.danger
    } else {
        palette.fg
    };
    let center = row.y + row.height as i32 / 2;
    let weight = if selected && item.enabled {
        TextWeight::Strong
    } else {
        TextWeight::Regular
    };
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &item.label,
        row.x + 10,
        center,
        color,
        row.width.saturating_sub(20),
        weight,
    );
    row
}
