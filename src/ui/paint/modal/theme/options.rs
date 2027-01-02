// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme option rows: mode, preset pair, background and high contrast.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls::{self, TextWeight};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    mut y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> i32 {
    let header_h = (20.0 * scale).round().max(16.0) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        &view.options_title,
        rect.x + pad,
        y + header_h / 2,
        palette.accent,
        inner_w,
    );
    y += header_h;
    let gap = (8.0 * scale).round().max(4.0) as u32;
    let col_w = inner_w.saturating_sub(gap) / 2;
    let row_h = (24.0 * scale).round().max(22.0) as u32;
    for (index, (label, value)) in view.options.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = rect.x + pad + col as i32 * (col_w as i32 + gap as i32);
        let top = y + row as i32 * row_h as i32;
        let cell = Rect::new(x, top, col_w, row_h);
        let focused = view.option_focus == Some(index);
        if focused {
            controls::panel(
                canvas,
                cell,
                palette.sidebar_row_selected,
                window::ui::Color::TRANSPARENT,
                (5.0 * scale).max(3.0),
            );
        }
        let center = top + (row_h / 2) as i32;
        let half = col_w / 2;
        controls::label(
            canvas,
            &mut fonts.small,
            label,
            x + 6,
            center,
            palette.muted,
            half.saturating_sub(8),
        );
        controls::label_weighted(
            canvas,
            &mut fonts.small,
            value,
            x + 6 + half as i32,
            center,
            if focused {
                palette.tab_active_fg
            } else {
                palette.fg
            },
            half.saturating_sub(6),
            if focused {
                TextWeight::Strong
            } else {
                TextWeight::Regular
            },
        );
        hit.modal.push((cell, ModalHit::ThemeOption(index)));
    }
    let rows = view.options.len().div_ceil(2);
    y + rows as i32 * row_h as i32 + (6.0 * scale) as i32
}
