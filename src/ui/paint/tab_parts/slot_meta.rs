// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab slot title, badges and close button painting.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;

use super::super::controls::{self, TextWeight};
use super::close::paint_close;

#[allow(clippy::too_many_arguments)]
pub(super) fn title(
    canvas: &mut Canvas,
    item: &TabWidgetItem,
    fonts: &mut UiFonts,
    title_x: i32,
    center: i32,
    title_max: u32,
    palette: &Palette,
) {
    let color = if item.active {
        palette.tab_active_fg
    } else {
        palette.tab_inactive_fg
    };
    let weight = if item.active {
        TextWeight::Strong
    } else {
        TextWeight::Medium
    };
    controls::label_weighted(
        canvas,
        &mut fonts.title,
        &item.title,
        title_x,
        center,
        color,
        title_max,
        weight,
    );
}

pub(super) fn close_button(
    canvas: &mut Canvas,
    close_rect: Rect,
    close_hovered: bool,
    active: bool,
    palette: &Palette,
    scale: f32,
) {
    if close_hovered {
        controls::panel(
            canvas,
            close_rect,
            palette.hover_overlay,
            Color::TRANSPARENT,
            6.0,
        );
    }
    let close_color = if close_hovered {
        palette.fg
    } else if active {
        palette.muted
    } else {
        palette.disabled_fg
    };
    paint_close(canvas, close_rect, close_color, scale);
}
