// SPDX-License-Identifier: GPL-3.0-or-later

//! One window-style palette row: label left, chord/hint right, tinted select.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::PaletteItem;
use crate::ui::palette::Palette;

use super::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_row(
    canvas: &mut Canvas,
    item: &PaletteItem,
    row: Rect,
    selected: bool,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) -> Rect {
    if selected {
        let select = palette
            .accent
            .mix(palette.popup_bg, if palette.light { 82 } else { 74 });
        controls::panel(
            canvas,
            row,
            select,
            window::ui::Color::TRANSPARENT,
            (7.0 * s).max(4.0),
        );
    }
    let qpad = (12.0 * s).round().max(6.0) as i32;
    let center = row.y + row.height as i32 / 2;
    let right = if !item.enabled && !item.description.is_empty() {
        &item.description
    } else if !item.shortcut.is_empty() {
        &item.shortcut
    } else {
        &item.description
    };
    let right_w = fonts.small.measure(right).min(row.width / 3);
    let label_w = row
        .width
        .saturating_sub(right_w.saturating_add((qpad * 2) as u32));
    let base = if !item.enabled {
        palette.disabled_fg
    } else if selected {
        palette.fg
    } else {
        palette.fg.mix(palette.muted, 28)
    };
    controls::label(
        canvas,
        &mut fonts.body,
        &item.title,
        row.x + qpad,
        center,
        base,
        label_w.max(1),
    );
    if right_w > 0 {
        controls::label(
            canvas,
            &mut fonts.small,
            right,
            row.right() - qpad - right_w as i32,
            center,
            palette.muted,
            right_w + 4,
        );
    }
    row
}
