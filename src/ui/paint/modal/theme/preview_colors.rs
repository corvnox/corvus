// SPDX-License-Identifier: GPL-3.0-or-later

//! ANSI swatch strip and quick color picker inside the theme preview card.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::theme::parse_hex;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    card: Rect,
    palette: &Palette,
    scale: f32,
) {
    let swatch = (10.0 * scale).round().max(6.0) as i32;
    let gap = (2.0 * scale).round().max(1.0) as i32;
    let inner_x = card.x + 8;
    let inner_w = card.width.saturating_sub(16);
    let y_ansi = card.bottom() - 8 - swatch;
    for (index, (_, hex)) in view.ansi.iter().enumerate() {
        let x = inner_x + index as i32 * (swatch + gap);
        if x + swatch > inner_x + inner_w as i32 {
            break;
        }
        let color = parse_hex(hex)
            .map(|rgb| window::ui::Color::rgb(rgb[0], rgb[1], rgb[2]))
            .unwrap_or(palette.border);
        canvas.fill_rect(x, y_ansi, swatch, swatch, color);
    }
    let count = view.palette_colors.len().max(1) as i32;
    let target = (24.0 * scale).round().max(24.0) as i32;
    let cell = ((inner_w as i32 - gap * (count - 1)) / count).clamp(target, 96);
    let y_quick = y_ansi - target - gap;
    for (index, hex) in view.palette_colors.iter().enumerate() {
        let rect = Rect::new(
            inner_x + index as i32 * (cell + gap),
            y_quick,
            cell as u32,
            target as u32,
        );
        let color = parse_hex(hex)
            .map(|rgb| window::ui::Color::rgb(rgb[0], rgb[1], rgb[2]))
            .unwrap_or(palette.border);
        canvas.fill_rect(rect.x, rect.y, cell, target, color);
        if view.palette_focus {
            canvas.rounded_rect_stroke(
                rect.x as f32,
                rect.y as f32,
                cell as f32,
                target as f32,
                1.0,
                1.0,
                palette.focus_ring,
            );
        }
        hit.modal.push((rect, ModalHit::ThemeColorPick(index)));
    }
}
