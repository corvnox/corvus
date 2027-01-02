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
        let border = if state.active {
            palette.border.mix(palette.accent, 22)
        } else {
            Color::TRANSPARENT
        };
        controls::panel(canvas, rect, fill, border, 7.0);
        if state.active {
            canvas.rounded_rect(
                rect.x as f32 + 2.0,
                rect.y as f32 + 6.0,
                2.0,
                rect.height.saturating_sub(12) as f32,
                1.0,
                palette.accent,
            );
        }
    }
}
