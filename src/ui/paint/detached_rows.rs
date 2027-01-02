// SPDX-License-Identifier: GPL-3.0-or-later

//! Detached session list rows with selection highlight.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::DetachedView;
use crate::ui::palette::Palette;

use super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &DetachedView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    mut y: i32,
    hint_y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    if view.rows.is_empty() {
        controls::label(
            canvas,
            &mut fonts.body,
            &view.empty,
            rect.x + pad,
            y + (24.0 * s) as i32,
            palette.muted,
            inner_w,
        );
    } else {
        let row_h = (32.0 * s).round().max(26.0) as i32;
        let visible = (((hint_y - y) / row_h).max(1) as usize).min(view.rows.len());
        let selected = view.selected.min(view.rows.len() - 1);
        let offset = if selected >= visible {
            selected + 1 - visible
        } else {
            0
        };
        hit.detached_offset = offset;
        for row in view.rows.iter().skip(offset).take(visible) {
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
                y + row_h / 2 + (10.0 * s) as i32,
                palette.muted,
                inner_w.saturating_sub(20),
            );
            hit.detached_rows.push(line);
            y += row_h;
        }
    }
}
