// SPDX-License-Identifier: GPL-3.0-or-later

//! Minimalist workspace slot: title, close button and selected indicator.

use window::ui::{Canvas, Color};

use crate::geometry::Rect;
use crate::theme::{ResolvedTheme, parse_hex};
use crate::ui::fonts::UiFonts;
use crate::ui::hit::WorkspaceHit;
use crate::ui::model::WorkspaceTabItem;
use crate::ui::palette::Palette;

use crate::ui::paint::controls;
use crate::ui::paint::tab_parts::paint_close;

use super::indicator;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(
    canvas: &mut Canvas,
    item: &WorkspaceTabItem,
    rect: Rect,
    palette: &Palette,
    fonts: &mut UiFonts,
    scale: f32,
    close_size: u32,
    theme: &ResolvedTheme,
    hovered: bool,
) -> WorkspaceHit {
    let radius = (theme.radius.min(8) as f32 * scale).max(4.0);
    let accent = item
        .accent
        .as_deref()
        .and_then(parse_hex)
        .map(|rgb| Color::rgb(rgb[0], rgb[1], rgb[2]))
        .unwrap_or(palette.workspace_dot);
    let inner = Rect::new(
        rect.x + 2,
        rect.y + 3,
        rect.width.saturating_sub(4),
        rect.height.saturating_sub(6),
    );
    if item.active {
        indicator::paint_selected(canvas, inner, accent, palette, scale, radius);
    } else if hovered {
        controls::panel(
            canvas,
            inner,
            palette.hover_overlay,
            Color::TRANSPARENT,
            radius,
        );
    }
    let pad = (8.0 * scale).round().max(4.0) as i32;
    let center = rect.y + (rect.height / 2) as i32;
    indicator::paint_dot(canvas, item, inner, pad, center, accent, palette, scale);
    let close_rect = Rect::new(
        inner.right() - pad - close_size as i32,
        center - (close_size as i32) / 2,
        close_size,
        close_size,
    );
    let title_x = inner.x + pad + (11.0 * scale) as i32;
    let title_max = close_rect.x.saturating_sub(title_x + 4).max(0) as u32;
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
    let close_color = if item.active {
        palette.muted
    } else {
        palette.disabled_fg
    };
    paint_close(canvas, close_rect, close_color, scale);
    WorkspaceHit {
        rect,
        workspace: item.workspace,
        close: Some(close_rect),
    }
}
