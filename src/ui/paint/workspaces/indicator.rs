// SPDX-License-Identifier: GPL-3.0-or-later

//! Workspace selected surface, compact underline and workspace icon.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::ui::icons;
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
        palette.tab_active_bg,
        palette.border.mix(palette.background, 30),
        radius,
    );
    let dot = (6.0 * scale).round().max(4.0);
    canvas.circle(
        inner.x as f32 + 10.0 * scale,
        inner.y as f32 + inner.height as f32 / 2.0,
        dot / 2.0,
        accent,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_icon(
    canvas: &mut Canvas,
    item: &WorkspaceTabItem,
    inner: Rect,
    pad: i32,
    accent: Color,
    palette: &Palette,
    scale: f32,
) {
    let color = if item.attention {
        palette.attention
    } else {
        accent
    };
    let size = (14.0 * scale).round().max(10.0) as u32;
    let rect = Rect::new(
        inner.x + pad,
        inner.y + (inner.height.saturating_sub(size) / 2) as i32,
        size,
        size,
    );
    if item.attention {
        icons::attention(canvas, rect, color, scale);
    } else {
        icons::workspace(canvas, rect, color, scale);
    }
}
