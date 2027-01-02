// SPDX-License-Identifier: GPL-3.0-or-later

//! Top bar search capsule opening the quick-open palette.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::i18n::{keys, text};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::icons;
use crate::ui::model::{ChromeButton, ChromeModel};
use crate::ui::paint::controls;
use crate::ui::palette::Palette;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_search(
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
    let width = ((210.0 * s).round() as u32)
        .min(bar.width / 4)
        .max((96.0 * s).round() as u32);
    let y = bar.y + (bar.height - btn) as i32 / 2;
    let rect = Rect::new(right_x - width as i32, y, width, btn);
    let hovered = model.hover.button == Some(ChromeButton::QuickOpen);
    let fill = if hovered {
        palette.hover_overlay
    } else {
        palette.chrome_bg.mix(palette.background, 30)
    };
    controls::panel(
        canvas,
        rect,
        fill,
        palette.border.mix(palette.background, 20),
        (7.0 * s).max(4.0),
    );
    let icon_size = (13.0 * s).round().max(10.0) as u32;
    let icon_rect = Rect::new(
        rect.x + (8.0 * s) as i32,
        rect.y + (rect.height.saturating_sub(icon_size) / 2) as i32,
        icon_size,
        icon_size,
    );
    icons::search(canvas, icon_rect, palette.muted, s);
    controls::label(
        canvas,
        &mut fonts.small,
        text(model.lang, keys::common::SIDEBAR_SEARCH),
        icon_rect.right() + (6.0 * s) as i32,
        rect.y + (rect.height / 2) as i32,
        palette.muted,
        rect.width.saturating_sub((44.0 * s) as u32),
    );
    hit.quick_open_button = Some(rect);
    rect.x - (3.0 * s).round().max(1.0) as i32
}
