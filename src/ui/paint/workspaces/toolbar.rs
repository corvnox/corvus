// SPDX-License-Identifier: GPL-3.0-or-later

//! Top bar toolbar: search capsule, files, settings and welcome controls.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::paint::controls;
use crate::ui::palette::Palette;

use super::toolbar_search::paint_search;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    fonts: &mut UiFonts,
    bar: Rect,
    btn: u32,
    right_x: i32,
    s: f32,
) -> i32 {
    let gap = (3.0 * s).round().max(1.0) as i32;
    let y = bar.y + (bar.height - btn) as i32 / 2;
    let mut x = right_x;
    for (button, slot) in [
        (ChromeButton::Welcome, 0u8),
        (ChromeButton::Settings, 1),
        (ChromeButton::Files, 2),
    ] {
        let rect = Rect::new(x - btn as i32, y, btn, btn);
        let hovered = model.hover.button == Some(button);
        let pressed = model.hover.pressed_button == Some(button);
        if hovered || pressed {
            controls::panel(
                canvas,
                rect,
                if pressed {
                    palette.pressed_overlay
                } else {
                    palette.hover_overlay
                },
                Color::TRANSPARENT,
                (6.0 * s).max(3.0),
            );
        }
        let color = if hovered || pressed {
            palette.fg
        } else {
            palette.muted
        };
        match slot {
            0 => icons::info(canvas, rect, color, s),
            1 => icons::settings(canvas, rect, color, s),
            _ => icons::folder(canvas, rect, color, s),
        }
        match slot {
            0 => hit.welcome_button = Some(rect),
            1 => hit.settings_button = Some(rect),
            _ => hit.files_button = Some(rect),
        }
        x = rect.x - gap;
    }
    paint_search(canvas, hit, model, palette, fonts, bar, btn, x, s)
}
