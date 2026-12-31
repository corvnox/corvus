// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab slot painting: background, accent, icon, title, badges and progress.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::theme::{ResolvedTheme, parse_hex};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::TabHit;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;

use super::super::controls;
use super::close::paint_close;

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
) -> TabHit {
    let radius = (theme.radius as f32 * scale).max(0.0);
    let bg = if item.active {
        palette.tab_active_bg
    } else if hovered {
        palette.hover_overlay
    } else {
        palette.terminal_strip_bg.mix(palette.tab_active_bg, 25)
    };
    let inner = Rect::new(
        rect.x + 2,
        rect.y,
        rect.width.saturating_sub(4),
        rect.height,
    );
    controls::panel(canvas, inner, bg, Color::TRANSPARENT, radius);
    let accent = item
        .accent
        .as_deref()
        .and_then(parse_hex)
        .map(|rgb| Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(palette.indicator);
    if item.active {
        canvas.fill_rect(inner.x, inner.bottom() - 2, inner.width as i32, 2, accent);
    }
    let pad = (8.0 * scale).round().max(4.0) as i32;
    let center = rect.y + (rect.height / 2) as i32;
    let icon_color = if item.kind == "ssh" {
        palette.attention
    } else {
        accent
    };
    canvas.circle(
        (inner.x + pad) as f32 + 4.0 * scale,
        center as f32,
        (3.4 * scale).max(2.0),
        icon_color,
    );
    let close_rect = Rect::new(
        inner.right() - pad - close_size as i32,
        center - close_size as i32 / 2,
        close_size,
        close_size,
    );
    let reserve = (pad as u32) * 2 + (14.0 * scale) as u32 + close_size;
    let title_max = rect.width.saturating_sub(reserve);
    let title_x = inner.x + pad + (12.0 * scale) as i32;
    let title_color = if item.active {
        palette.tab_active_fg
    } else {
        palette.tab_inactive_fg
    };
    let title = controls::fit_text(&mut fonts.title, &item.title, title_max);
    controls::label(
        canvas,
        &mut fonts.title,
        &title,
        title_x,
        center,
        title_color,
        title_max,
    );
    super::badges::paint(canvas, item, inner, center, close_rect, palette, scale);
    paint_close(canvas, close_rect, palette.tab_inactive_fg, scale);
    TabHit {
        rect,
        tab: item.tab,
        close: Some(close_rect),
    }
}
