// SPDX-License-Identifier: GPL-3.0-or-later

//! Muted informational row for empty states and no results.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::icons;
use crate::ui::palette::Palette;

use super::super::controls;

pub(super) fn paint_hint(
    canvas: &mut Canvas,
    palette: &Palette,
    fonts: &mut UiFonts,
    rect: Rect,
    text: &str,
    icon: bool,
) {
    let y_center = rect.y + (rect.height / 2) as i32;
    let x = rect.x + 8;
    if icon {
        icons::search(
            canvas,
            Rect::new(x, rect.y, 16, rect.height),
            palette.muted,
            1.0,
        );
    }
    controls::label(
        canvas,
        &mut fonts.small,
        text,
        x + if icon { 20 } else { 0 },
        y_center,
        palette.muted,
        rect.width.saturating_sub(if icon { 36 } else { 16 }),
    );
}
