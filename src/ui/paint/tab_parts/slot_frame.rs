// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab slot surface, accent bar and leading icon painting.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::theme::parse_hex;
use crate::ui::icons;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;

use super::super::controls;

pub(super) fn accent(item: &TabWidgetItem, palette: &Palette) -> Color {
    item.accent
        .as_deref()
        .and_then(parse_hex)
        .map(|rgb| Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(palette.indicator)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn surface(
    canvas: &mut Canvas,
    item: &TabWidgetItem,
    inner: Rect,
    radius: f32,
    palette: &Palette,
    hovered: bool,
    pressed: bool,
    hover_phase: f32,
) {
    if item.active {
        controls::panel(
            canvas,
            inner,
            palette.tab_active_bg,
            palette.border.mix(palette.background, 30),
            radius,
        );
        return;
    }
    let base = palette.terminal_strip_bg.mix(palette.tab_active_bg, 20);
    controls::panel(canvas, inner, base, Color::TRANSPARENT, radius);
    if hovered || pressed {
        let alpha = (255.0 * hover_phase.clamp(0.0, 1.0)) as u8;
        let fill = if pressed {
            palette.pressed_overlay
        } else {
            palette.hover_overlay
        };
        controls::panel(
            canvas,
            inner,
            fill.with_alpha(alpha),
            Color::TRANSPARENT,
            radius,
        );
    }
}

pub(super) fn active_bar(canvas: &mut Canvas, inner: Rect, accent: Color, scale: f32) {
    let max_bar = inner.width.saturating_sub(12).max(1) as f32;
    let bar_w = (20.0 * scale).round().max(12.0).min(max_bar) as u32;
    let bar_x = inner.x + (inner.width.saturating_sub(bar_w) / 2) as i32;
    let bar_h = (2.0 * scale).round().max(1.0) as i32;
    canvas.fill_rect(bar_x, inner.bottom() - bar_h, bar_w as i32, bar_h, accent);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn icon(
    canvas: &mut Canvas,
    item: &TabWidgetItem,
    inner: Rect,
    pad: i32,
    rect: Rect,
    accent: Color,
    palette: &Palette,
    scale: f32,
) -> u32 {
    let size = (14.0 * scale).round().max(10.0) as u32;
    let icon_rect = Rect::new(inner.x + pad, rect.y, size, rect.height);
    let color = if item.kind == "ssh" {
        palette.attention
    } else {
        accent
    };
    if item.kind == "ssh" {
        icons::terminal_ssh(canvas, icon_rect, color, scale);
    } else {
        icons::terminal_local(canvas, icon_rect, color, scale);
    }
    size
}
