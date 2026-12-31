// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace selected surface, compact underline and accent dot.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::model::WorkspaceTabItem;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;

pub(super) fn paint_selected(
    canvas: &mut Canvas,
    inner: Rect,
    accent: Color,
    palette: &Palette,
    scale: f32,
    radius: f32,
) {
    controls::panel(
        canvas,
        inner,
        palette.sidebar_row_selected,
        Color::TRANSPARENT,
        radius,
    );
    let max_bar = inner.width.saturating_sub(12).max(1) as f32;
    let bar_w = (24.0 * scale).round().max(12.0).min(max_bar) as u32;
    let bar_x = inner.x + (inner.width.saturating_sub(bar_w) / 2) as i32;
    let bar_h = (2.0 * scale).round().max(1.0) as i32;
    canvas.fill_rect(bar_x, inner.bottom() - bar_h, bar_w as i32, bar_h, accent);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_dot(
    canvas: &mut Canvas,
    item: &WorkspaceTabItem,
    inner: Rect,
    pad: i32,
    center: i32,
    accent: Color,
    palette: &Palette,
    scale: f32,
) {
    let color = if item.attention {
        palette.attention
    } else {
        accent
    };
    canvas.circle(
        (inner.x + pad) as f32 + 3.0 * scale,
        center as f32,
        (2.8 * scale).max(1.6),
        color,
    );
}
