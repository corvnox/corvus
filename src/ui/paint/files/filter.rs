// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounded search-capsule filter field inside the files tree island.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::icons;
use crate::ui::model::FilesView;
use crate::ui::palette::Palette;

use super::super::controls;

pub(super) fn paint(
    canvas: &mut Canvas,
    view: &FilesView,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    s: f32,
) {
    let fill = if palette.light {
        palette.background.mix(window::ui::Color::BLACK, 4)
    } else {
        palette.background.mix(window::ui::Color::WHITE, 5)
    };
    controls::panel(
        canvas,
        rect,
        fill,
        palette.border.mix(palette.background, 20),
        (7.0 * s).max(4.0),
    );
    let icon_size = (14.0 * s).round().max(10.0) as u32;
    let icon_rect = Rect::new(
        rect.x + (8.0 * s) as i32,
        rect.y + (rect.height.saturating_sub(icon_size) / 2) as i32,
        icon_size,
        icon_size,
    );
    icons::search(canvas, icon_rect, palette.muted, s);
    let shown = if view.filter.is_empty() {
        &view.filter_placeholder
    } else {
        &view.filter
    };
    let color = if view.filter.is_empty() {
        palette.muted
    } else {
        palette.fg
    };
    controls::label(
        canvas,
        &mut fonts.small,
        shown,
        icon_rect.right() + (6.0 * s) as i32,
        rect.y + (rect.height / 2) as i32,
        color,
        rect.right()
            .saturating_sub(icon_rect.right() + (12.0 * s) as i32) as u32,
    );
}
