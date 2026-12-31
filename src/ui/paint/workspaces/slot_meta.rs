// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace slot title, close target and hover states.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::fonts::UiFonts;
use crate::ui::model::WorkspaceTabItem;
use crate::ui::palette::Palette;

use crate::ui::paint::controls::{self, TextWeight};
use crate::ui::paint::tab_parts::paint_close;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    canvas: &mut Canvas,
    item: &WorkspaceTabItem,
    inner: Rect,
    rect: Rect,
    pad: i32,
    close_size: u32,
    center: i32,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    close_hovered: bool,
) -> Rect {
    let close_rect = Rect::new(
        inner.right() - pad - close_size as i32,
        center - (close_size as i32) / 2,
        close_size,
        close_size,
    );
    let title_x = inner.x + pad + (14.0 * scale) as i32 + (6.0 * scale) as i32;
    let title_max = close_rect.x.saturating_sub(title_x + 4).max(0) as u32;
    let title_color = if item.active {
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
        title_color,
        title_max,
        weight,
    );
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
    } else if item.active {
        palette.muted
    } else {
        palette.disabled_fg
    };
    let _ = rect;
    paint_close(canvas, close_rect, close_color, scale);
    close_rect
}
