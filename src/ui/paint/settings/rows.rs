// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings/keymap row list with section labels, values and selection.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::model::SettingsView;
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &SettingsView,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) {
    if view.rows.is_empty() {
        return;
    }
    let row_h = (26.0 * scale).round().max(20.0) as i32;
    let visible = (rect.height as i32 / row_h).max(1) as usize;
    let selected = view.selected.min(view.rows.len() - 1);
    let offset = if selected >= visible {
        selected + 1 - visible
    } else {
        0
    };
    hit.settings_offset = offset;
    let mut y = rect.y;
    for row in view.rows.iter().skip(offset).take(visible) {
        let row_rect = Rect::new(rect.x, y, rect.width, row_h as u32);
        if row.selected {
            controls::panel(
                canvas,
                row_rect,
                palette.sidebar_row_selected,
                window::ui::Color::TRANSPARENT,
                (5.0 * scale).max(3.0),
            );
            canvas.fill_rect(
                row_rect.x,
                row_rect.y + 3,
                2,
                row_rect.height.saturating_sub(6) as i32,
                palette.accent,
            );
        }
        let label = match &row.section {
            Some(section) => format!("{section} · {}", row.label),
            None => row.label.clone(),
        };
        let max_value_w = rect.width / 2;
        let fitted_value = controls::fit_text(&mut fonts.small, &row.value, max_value_w);
        let value_w = fonts.small.measure(&fitted_value);
        let label_w = rect.width.saturating_sub(value_w + 28);
        controls::label_weighted(
            canvas,
            &mut fonts.body,
            &label,
            row_rect.x + 10,
            y + row_h / 2,
            if row.selected {
                palette.tab_active_fg
            } else {
                palette.fg
            },
            label_w,
            if row.selected {
                TextWeight::Strong
            } else {
                TextWeight::Regular
            },
        );
        controls::label(
            canvas,
            &mut fonts.small,
            &fitted_value,
            row_rect.right() - 10 - value_w as i32,
            y + row_h / 2,
            if row.selected {
                palette.accent
            } else {
                palette.muted
            },
            value_w + 4,
        );
        hit.settings_rows.push(row_rect);
        y += row_h;
    }
}
