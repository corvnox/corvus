// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace bar SSH manager button painting.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::HitMap;
use crate::ui::paint::controls;
use crate::ui::palette::Palette;
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_ssh(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    bar: Rect,
    right_pad: i32,
    height: u32,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
    hovered: bool,
) -> Rect {
    let text = "SSH";
    let width = fonts.small.measure(text).saturating_add((22.0 * s) as u32);
    let rect = Rect::new(
        bar.right() - right_pad - width as i32,
        bar.y + (bar.height - height) as i32 / 2,
        width,
        height,
    );
    controls::panel(
        canvas,
        rect,
        if hovered {
            palette.hover_overlay
        } else {
            palette.control_bg()
        },
        palette.border,
        (6.0 * s).max(3.0),
    );
    let x = rect.x + ((rect.width.saturating_sub(fonts.small.measure(text))) / 2) as i32;
    controls::label(
        canvas,
        &mut fonts.small,
        text,
        x,
        rect.y + (rect.height / 2) as i32,
        palette.fg,
        rect.width.saturating_sub(6),
    );
    hit.manage_ssh = Some(rect);
    rect
}
