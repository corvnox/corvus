// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme preset selector buttons with swatches and selected highlight.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::theme::parse_hex;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::{HitMap, ModalHit};
use crate::ui::model::ThemeView;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    view: &ThemeView,
    rect: Rect,
    pad: i32,
    inner_w: u32,
    y: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> i32 {
    let gap = (6.0 * scale).round().max(3.0) as u32;
    let cols = 3u32;
    let btn_w = inner_w.saturating_sub(gap * (cols - 1)) / cols;
    let btn_h = (26.0 * scale).round().max(24.0) as u32;
    let mut row_y = y;
    for (index, (preset, selected)) in view.presets.iter().enumerate() {
        let col = index as u32 % cols;
        let row = index as u32 / cols;
        if col == 0 && row > 0 {
            row_y += btn_h as i32 + gap as i32;
        }
        let x = rect.x + pad + col as i32 * (btn_w as i32 + gap as i32);
        let r = Rect::new(x, row_y, btn_w, btn_h);
        let fill = if *selected {
            palette.accent
        } else {
            palette.control_bg()
        };
        let fg = if *selected {
            palette.background
        } else {
            palette.fg
        };
        controls::panel(
            canvas,
            r,
            fill,
            if *selected {
                palette.accent
            } else {
                palette.border
            },
            5.0,
        );
        let spec = preset.spec();
        let swatch = (10.0 * scale).round().max(6.0) as i32;
        let mut sx = r.x + 6;
        for hex in [spec.background, spec.accent, spec.foreground] {
            let color = parse_hex(hex)
                .map(|rgb| window::ui::Color::rgb(rgb[0], rgb[1], rgb[2]))
                .unwrap_or(palette.border);
            canvas.fill_rect(
                sx,
                row_y + (btn_h as i32 - swatch) / 2,
                swatch,
                swatch,
                color,
            );
            sx += swatch + 2;
        }
        let label_x = sx + 4;
        controls::label(
            canvas,
            &mut fonts.small,
            preset.label(),
            label_x,
            row_y + (btn_h / 2) as i32,
            fg,
            r.right().saturating_sub(label_x + 4) as u32,
        );
        hit.modal.push((r, ModalHit::ThemePreset(*preset)));
    }
    row_y + btn_h as i32 + (6.0 * scale) as i32
}
