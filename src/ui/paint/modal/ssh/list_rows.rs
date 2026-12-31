// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH profile list rows with selection highlight and hit rects.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::SshView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_rows(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SshView,
    content: Rect,
    list_bottom: i32,
    row_h: u32,
    max_rows: usize,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    let selected = view.selected.unwrap_or(0);
    let offset = if selected >= max_rows {
        selected + 1 - max_rows
    } else {
        0
    };
    let mut y = content.y;
    for (index, profile) in view.profiles.iter().enumerate().skip(offset).take(max_rows) {
        if y + row_h as i32 > list_bottom + row_h as i32 {
            break;
        }
        let row = Rect::new(content.x, y, content.width, row_h);
        if view.selected == Some(index) {
            controls::panel(
                canvas,
                row,
                palette.sidebar_row_selected,
                palette.accent,
                (6.0 * scale).max(3.0),
            );
        }
        let center = row.y + (row_h / 2) as i32;
        let max_w = row.width.saturating_sub(20);
        controls::label(
            canvas,
            &mut fonts.body,
            profile.label(),
            row.x + 10,
            center - (7.0 * scale) as i32,
            palette.fg,
            max_w,
        );
        controls::label(
            canvas,
            &mut fonts.small,
            &profile.destination(),
            row.x + 10,
            center + (7.0 * scale) as i32,
            palette.muted,
            max_w,
        );
        hit.modal.push((row, ModalHit::SshProfile(index)));
        y += row_h as i32;
    }
}
