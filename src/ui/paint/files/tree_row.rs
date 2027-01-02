// SPDX-License-Identifier: GPL-3.0-or-later

//! One files tree row: soft selection, indent, chevron, icon and name.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::FilesRowView;
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    row: &FilesRowView,
    rect: Rect,
    y: i32,
    row_h: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let row_rect = Rect::new(rect.x, y + 1, rect.width, (row_h - 2).max(1) as u32);
    if row.selected {
        controls::panel(
            canvas,
            row_rect,
            palette.sidebar_row_selected,
            palette.border.mix(palette.accent, 22),
            (6.0 * s).max(4.0),
        );
        canvas.rounded_rect(
            row_rect.x as f32 + 2.0,
            row_rect.y as f32 + 5.0,
            2.0,
            row_rect.height.saturating_sub(10) as f32,
            1.0,
            palette.accent,
        );
    }
    let indent = (row.depth as i32 * (12.0 * s) as i32).min((rect.width / 3) as i32);
    let x = row_rect.x + indent + (6.0 * s) as i32;
    let icon_size = (15.0 * s).round().max(11.0) as u32;
    let icon_y = y + (row_h - icon_size as i32) / 2;
    let text_x = if row.is_dir {
        let chevron = Rect::new(x, icon_y, icon_size, icon_size);
        icons::chevron(
            canvas,
            chevron,
            palette.muted,
            if row.expanded { 1.0 } else { 0.0 },
            s,
        );
        let folder = Rect::new(x + icon_size as i32, icon_y, icon_size, icon_size);
        icons::folder(canvas, folder, palette.accent, s);
        folder.right() + (4.0 * s) as i32
    } else {
        let file = Rect::new(x, icon_y, icon_size, icon_size);
        icons::file(canvas, file, palette.muted, s);
        file.right() + (4.0 * s) as i32
    };
    let color = if row.selected {
        palette.tab_active_fg
    } else {
        palette.fg
    };
    let width = row_rect.right().saturating_sub(text_x + 4).max(0) as u32;
    controls::label_weighted(
        canvas,
        &mut fonts.body,
        &row.name,
        text_x,
        y + row_h / 2,
        color,
        width,
        if row.selected {
            TextWeight::Strong
        } else {
            TextWeight::Regular
        },
    );
    hit.file_rows
        .push(Rect::new(rect.x, y, rect.width, row_h as u32));
}
