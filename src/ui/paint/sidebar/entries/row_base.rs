// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared sidebar row accent, background, hit and focus painting.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::model::sidebar::SidebarItem;
use crate::theme::parse_hex;
use crate::ui::hit::HitMap;
use crate::ui::model::ChromeModel;
use crate::ui::palette::Palette;

use super::super::super::controls;
use super::markers;

pub(super) fn accent(raw: Option<&str>, palette: &Palette) -> Color {
    raw.and_then(parse_hex)
        .map(|rgb| Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(palette.accent)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn setup(
    canvas: &mut Canvas,
    palette: &Palette,
    rect: Rect,
    active: bool,
    hovered: bool,
    pressed: bool,
    accent: Color,
    s: f32,
) -> Color {
    let fill = if pressed {
        Some(palette.pressed_overlay)
    } else if active {
        Some(palette.sidebar_row_selected)
    } else if hovered {
        Some(palette.sidebar_row_hover)
    } else {
        None
    };
    if let Some(fill) = fill {
        controls::panel(canvas, rect, fill, Color::TRANSPARENT, (6.0 * s).max(3.0));
        if active {
            let w = (2.0 * s).round().max(1.0) as u32;
            canvas.fill_rect(
                rect.x,
                rect.y + 5,
                w as i32,
                rect.height.saturating_sub(10) as i32,
                accent,
            );
        }
    }
    fill.unwrap_or(palette.sidebar_bg)
}

pub(super) fn finish(
    canvas: &mut Canvas,
    hit: &mut HitMap,
    model: &ChromeModel,
    palette: &Palette,
    rect: Rect,
    item: SidebarItem,
    s: f32,
) {
    let focused =
        model.sidebar.model.keyboard_focused && model.sidebar.model.focus.as_ref() == Some(&item);
    hit.sidebar_items.push((rect, item));
    if focused {
        markers::focus(canvas, rect, palette, s);
    }
}
