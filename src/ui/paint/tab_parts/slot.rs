// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab slot orchestration: surface, icon, weighted title, badges and close.

use window::ui::Canvas;

use crate::geometry::Rect;
use crate::theme::ResolvedTheme;
use crate::ui::fonts::UiFonts;
use crate::ui::hit::TabHit;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;

use super::slot_frame;

/// Paints one tab slot and returns its hit record.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_tab(
    canvas: &mut Canvas,
    item: &TabWidgetItem,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    close_size: u32,
    theme: &ResolvedTheme,
    hovered: bool,
    pressed: bool,
    close_hovered: bool,
    hover_phase: f32,
) -> TabHit {
    let radius = (theme.radius.min(10) as f32 * scale).max(5.0);
    let inner = Rect::new(
        rect.x + 2,
        rect.y,
        rect.width.saturating_sub(4),
        rect.height,
    );
    slot_frame::surface(
        canvas,
        item,
        inner,
        radius,
        palette,
        hovered,
        pressed,
        hover_phase,
    );
    let accent = slot_frame::accent(item, palette);
    if item.active {
        slot_frame::active_bar(canvas, inner, accent, scale);
    }
    let pad = (7.0 * scale).round().max(4.0) as i32;
    let center = rect.y + (rect.height / 2) as i32;
    let icon_size = slot_frame::icon(canvas, item, inner, pad, rect, accent, palette, scale);
    let close_rect = Rect::new(
        inner.right() - pad - close_size as i32,
        center - close_size as i32 / 2,
        close_size,
        close_size,
    );
    let badges = super::badges::reserved(item, scale);
    let title_x = inner.x + pad + icon_size as i32 + (6.0 * scale) as i32;
    let title_max = close_rect
        .x
        .saturating_sub(title_x + 4 + badges as i32)
        .max(0) as u32;
    super::slot_meta::title(canvas, item, fonts, title_x, center, title_max, palette);
    let content_right = close_rect.x - pad / 2;
    super::badges::paint(
        canvas,
        item,
        inner,
        center,
        content_right,
        palette,
        fonts,
        scale,
    );
    super::slot_meta::close_button(
        canvas,
        close_rect,
        close_hovered,
        item.active,
        palette,
        scale,
    );
    TabHit {
        rect,
        tab: item.tab,
        close: Some(close_rect),
    }
}
