// SPDX-License-Identifier: GPL-3.0-or-later

//! Compact minimalist terminal tab slot painting.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::theme::{ResolvedTheme, parse_hex};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::TabHit;
use crate::ui::model::TabWidgetItem;
use crate::ui::palette::Palette;

use super::super::controls;
use super::super::tab_parts::paint_close;

/// Paints one compact terminal tab slot and returns its hit record.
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
) -> TabHit {
    let radius = (theme.radius.min(6) as f32 * scale).max(3.0);
    let accent = item
        .accent
        .as_deref()
        .and_then(parse_hex)
        .map(|rgb| Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(Color::from_rgb(theme.focus));
    if item.active {
        controls::panel(canvas, rect, palette.tab_active_bg, Color::TRANSPARENT, radius);
        let bar_w = (20.0 * scale)
            .round()
            .max(12.0)
            .min(rect.width.saturating_sub(12)) as u32;
        let bar_x = rect.x + (rect.width.saturating_sub(bar_w) / 2) as i32;
        let bar_h = (2.0 * scale).round().max(1.0) as i32;
        canvas.fill_rect(bar_x, rect.bottom() - bar_h, bar_w as i32, bar_h, palette.indicator);
    }
    let pad = (7.0 * scale).round().max(4.0) as i32;
    let center = rect.y + (rect.height / 2) as i32;
    let close_rect = Rect::new(
        rect.right() - pad - close_size as i32,
        center - close_size as i32 / 2,
        close_size,
        close_size,
    );
    let title_max = close_rect.x.saturating_sub(rect.x + pad + 4).max(0) as u32;
    let title_x = rect.x + pad;
    let title_color = if item.active {
        palette.tab_active_fg
    } else {
        palette.tab_inactive_fg
    };
    let title = controls::fit_text(&mut fonts.body, &item.title, title_max);
    controls::label(
        canvas,
        &mut fonts.body,
        &title,
        title_x,
        center,
        title_color,
        title_max,
    );
    super::super::tab_parts::badges::paint(
        canvas,
        item,
        rect,
        center,
        close_rect,
        palette,
        scale,
    );
    paint_close(canvas, close_rect, palette.muted, scale);
    TabHit {
        rect,
        tab: item.tab,
        close: Some(close_rect),
    }
}
