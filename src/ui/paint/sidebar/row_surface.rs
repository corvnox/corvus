// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar row background surface and active accent edge.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::palette::Palette;

use super::super::controls;
use super::rows::RowVisual;

pub(super) fn paint(canvas: &mut Canvas, palette: &Palette, rect: Rect, state: RowVisual) {
    let fill = if state.pressed {
        Some(palette.pressed_overlay)
    } else if state.active {
        Some(palette.sidebar_row_selected)
    } else if state.hovered {
        Some(palette.sidebar_row_hover)
    } else {
        None
    };
    if let Some(fill) = fill {
        controls::panel(canvas, rect, fill, Color::TRANSPARENT, 6.0);
        if state.active {
            canvas.fill_rect(
                rect.x,
                rect.y + 5,
                2,
                rect.height.saturating_sub(10) as i32,
                palette.accent,
            );
        }
    }
}
