// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme preset selector buttons.

use window::ui::Canvas;

use crate::geometry::Rect;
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
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
) -> i32 {
    let mut y = rect.y + pad + (32.0 * scale) as i32;
    let gap = (6.0 * scale).round().max(3.0) as u32;
    let count = view.presets.len().max(1) as u32;
    let btn_w = inner_w.saturating_sub(gap * (count - 1)) / count;
    let btn_h = (26.0 * scale).round().max(18.0) as u32;
    let mut x = rect.x + pad;
    for (preset, selected) in &view.presets {
        let r = Rect::new(x, y, btn_w, btn_h);
        let (fill, fg) = if *selected {
            (palette.accent, palette.background)
        } else {
            (palette.control_bg(), palette.fg)
        };
        controls::button(canvas, &mut fonts.small, r, preset.label(), fill, fg, 5.0);
        hit.modal.push((r, ModalHit::ThemePreset(*preset)));
        x += btn_w as i32 + gap as i32;
    }
    y += btn_h as i32 + (10.0 * scale) as i32;
    y
}
